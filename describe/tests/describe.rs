//! What the derive and a hand-written implementation record, through the public interface only.

use std::collections::BTreeMap;

use terrace_describe::{
    Bound, Bounds, Describe, Description, Element, Field, Leaf, Node, Reload, Shape, Sink,
};

#[derive(Describe)]
#[serde(deny_unknown_fields)]
#[expect(dead_code, reason = "the fields exist to be described")]
struct Document {
    /// Where it is hosted.
    url: String,
}

#[derive(Describe)]
#[expect(dead_code, reason = "the variants exist to be described")]
#[serde(rename_all = "snake_case")]
enum Level {
    Info,
    VeryLoud,
}

#[derive(Describe)]
#[expect(dead_code, reason = "the fields exist to be described")]
struct Config {
    /// Every document.
    #[config(element)]
    documents: BTreeMap<String, Document>,
    #[config(values, note = "quiet by default", reload = "live")]
    #[serde(default, alias = "verbosity")]
    level: Level,
    #[config(range(min = 0, exclusive_max = 1.5), secret)]
    rate: f64,
    #[config(nested)]
    nested: Option<Document>,
}

fn field(node: &Node) -> &Field {
    match node {
        Node::Field(field) => field,
        other => panic!("expected a field, found {other:?}"),
    }
}

#[test]
fn the_derive_records_everything_an_attribute_says() {
    let nodes = Description::of::<Config>().nodes;
    assert_eq!(nodes.len(), 4);

    let documents = field(&nodes[0]);
    assert_eq!(documents.name, "documents");
    assert_eq!(documents.docs, "Every document.");
    assert_eq!(documents.ty.as_deref(), Some("BTreeMap<String, Document>"));
    assert!(documents.required);
    let Some(Shape::Fields(element)) = &documents.element else {
        panic!("expected an element with fields")
    };
    assert_eq!(element.nodes[0], Node::DenyUnknownFields);
    assert_eq!(field(&element.nodes[1]).name, "url");

    let Node::Reload(Reload::Live, live) = &nodes[1] else {
        panic!("expected a live scope")
    };
    let level = field(&live.nodes[0]);
    assert_eq!(level.values, ["info", "very_loud"]);
    assert_eq!(level.aliases, ["verbosity"]);
    assert_eq!(level.note.as_deref(), Some("quiet by default"));
    assert!(!level.required);

    let rate = field(&nodes[2]);
    assert!(rate.secret);
    assert_eq!(
        rate.bounds,
        Some(
            Bounds::new()
                .min(Bound::Integer(0))
                .exclusive_max(Bound::Fractional(1.5))
        )
    );

    let Node::Optional(optional) = &nodes[3] else {
        panic!("expected an optional scope")
    };
    let Node::Nested(segment, inner) = &optional.nodes[0] else {
        panic!("expected a subtree")
    };
    assert_eq!(segment, "nested");
    assert_eq!(inner.nodes.len(), 2);
}

/// A scope swaps the record out while it runs. What was reported before it must still be there
/// after it, and in front of it.
#[test]
fn a_scope_keeps_what_surrounds_it() {
    struct Around;
    impl Describe for Around {
        fn describe(sink: &mut Sink) {
            sink.leaf(Leaf::new("before"));
            sink.nested("inner", |sink| sink.leaf(Leaf::new("within")));
            sink.leaf(Leaf::new("after"));
        }
    }

    let nodes = Description::of::<Around>().nodes;
    assert_eq!(field(&nodes[0]).name, "before");
    assert!(matches!(&nodes[1], Node::Nested(_, inner) if field(&inner.nodes[0]).name == "within"));
    assert_eq!(field(&nodes[2]).name, "after");
}

struct Cyclic;
impl Describe for Cyclic {
    fn describe(sink: &mut Sink) {
        sink.nested("again", <Self as Describe>::describe);
    }
}

struct CyclicElement;
impl Describe for CyclicElement {
    fn describe(sink: &mut Sink) {
        sink.repeated(
            Leaf::new("items").ty("Vec<CyclicElement>"),
            Element::Fields(<Self as Describe>::describe),
        );
    }
}

#[test]
#[should_panic(expected = "nests more than 32 levels deep")]
fn a_type_containing_itself_is_refused() {
    let _ = Description::of::<Cyclic>();
}

/// An element's sink starts with an empty path, so a limit counted from the path would never be
/// reached here and the stack would run out instead.
#[test]
#[should_panic(expected = "nests more than 32 levels deep")]
fn a_type_whose_elements_contain_itself_is_refused() {
    let _ = Description::of::<CyclicElement>();
}

#[test]
fn a_root_counts_towards_the_limit_and_is_not_recorded() {
    struct Deep;
    impl Describe for Deep {
        fn describe(sink: &mut Sink) {
            sink.nested("leaf", |sink| sink.leaf(Leaf::new("x")));
        }
    }
    let root = vec!["r"; 31].join(".");
    assert_eq!(Description::of_at::<Deep>(&root), Description::of::<Deep>());
    let too_deep = vec!["r"; 32].join(".");
    assert!(std::panic::catch_unwind(|| Description::of_at::<Deep>(&too_deep)).is_err());
}

/// serde offers a flattened type only its own keys, so it refuses none and cannot close the level
/// it is merged into. What it nests is still closed.
#[test]
fn a_flattened_type_does_not_close_its_parent() {
    #[derive(Describe)]
    #[serde(deny_unknown_fields)]
    #[expect(dead_code, reason = "the fields exist to be described")]
    struct Inner {
        #[config(nested)]
        document: Document,
    }

    #[derive(Describe)]
    #[expect(dead_code, reason = "the fields exist to be described")]
    struct Outer {
        #[serde(flatten)]
        #[config(nested)]
        inner: Inner,
        after: u8,
    }

    let nodes = Description::of::<Outer>().nodes;
    assert_eq!(nodes.len(), 2, "{nodes:?}");
    assert!(
        matches!(&nodes[0], Node::Nested(_, inner) if inner.nodes[0] == Node::DenyUnknownFields)
    );
    assert_eq!(field(&nodes[1]).name, "after");
}

#[test]
fn a_parent_stays_closed_around_what_it_flattens() {
    struct Closed;
    impl Describe for Closed {
        fn describe(sink: &mut Sink) {
            sink.flatten(Sink::deny_unknown_fields);
            sink.deny_unknown_fields();
        }
    }
    assert_eq!(Description::of::<Closed>().nodes, [Node::DenyUnknownFields]);
}

struct CyclicFlatten;
impl Describe for CyclicFlatten {
    fn describe(sink: &mut Sink) {
        sink.flatten(<Self as Describe>::describe);
    }
}

#[test]
#[should_panic(expected = "nests more than 32 levels deep")]
fn a_type_flattened_into_itself_is_refused() {
    let _ = Description::of::<CyclicFlatten>();
}
