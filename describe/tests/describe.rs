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

/// A scope records into a sink of its own. What was reported before it must still be there after it,
/// and in front of it.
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

/// Descends through every level the limit leaves, which fails if a level is still counted as open.
fn descend(sink: &mut Sink, levels: usize) {
    if levels > 0 {
        sink.nested("level", |sink| descend(sink, levels - 1));
    }
}

#[test]
fn a_callback_that_panics_leaves_no_trace_in_the_sink() {
    fn fails(sink: &mut Sink) {
        sink.leaf(Leaf::new("discarded"));
        panic!("the callback fails");
    }

    /// Opens a scope whose callback panics.
    type Open = fn(&mut Sink);

    fn described(open: Option<Open>) -> String {
        struct Catching;
        thread_local! {
            static OPEN: std::cell::Cell<Option<Open>> = const { std::cell::Cell::new(None) };
        }
        impl Describe for Catching {
            fn describe(sink: &mut Sink) {
                sink.leaf(Leaf::new("before"));
                if let Some(open) = OPEN.get() {
                    let caught =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| open(sink)));
                    assert!(caught.is_err(), "the panic must propagate out of the scope");
                }
                sink.leaf(Leaf::new("after"));
                sink.deny_unknown_fields();
                descend(sink, terrace_describe::MAX_DEPTH);
            }
        }
        OPEN.set(open);
        format!("{:?}", Description::of::<Catching>())
    }

    let untouched = described(None);
    let scopes: [(&str, Open); 5] = [
        ("optional", |sink| sink.optional(fails)),
        ("reload", |sink| sink.reload(Reload::Live, fails)),
        ("nested", |sink| sink.nested("inner", fails)),
        ("flatten", |sink| sink.flatten(fails)),
        ("optional in flatten", |sink| {
            sink.flatten(|sink| sink.optional(fails));
        }),
    ];
    for (name, open) in scopes {
        assert_eq!(described(Some(open)), untouched, "{name}");
    }
}

#[test]
fn a_panic_caught_in_a_flattened_type_does_not_let_it_close_the_level() {
    struct Inner;
    impl Describe for Inner {
        fn describe(sink: &mut Sink) {
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                sink.nested("inner", |_| panic!("the callback fails"));
            }));
            assert!(caught.is_err());
            sink.deny_unknown_fields();
        }
    }
    struct Outer;
    impl Describe for Outer {
        fn describe(sink: &mut Sink) {
            sink.flatten(Inner::describe);
        }
    }
    assert_eq!(format!("{:?}", Description::of::<Outer>().nodes), "[]");
}

#[test]
fn a_scope_inside_a_flattened_type_does_not_close_the_parent() {
    struct Outer;
    impl Describe for Outer {
        fn describe(sink: &mut Sink) {
            sink.flatten(|sink| {
                sink.optional(Sink::deny_unknown_fields);
                sink.reload(Reload::Live, Sink::deny_unknown_fields);
            });
        }
    }
    let described = format!("{:?}", Description::of::<Outer>());
    assert!(!described.contains("DenyUnknownFields"), "{described}");
}

#[test]
fn the_limit_names_the_whole_path_through_every_scope_and_after_a_caught_panic() {
    struct Cycle;
    impl Describe for Cycle {
        fn describe(sink: &mut Sink) {
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                sink.nested("abandoned", |_| panic!("the callback fails"));
            }));
            let Err(payload) = caught else {
                unreachable!("the callback always panics");
            };
            // At the limit it is `nested` itself that panics, which is the message under test.
            if payload.downcast_ref::<&str>() != Some(&"the callback fails") {
                std::panic::resume_unwind(payload);
            }
            sink.optional(|sink| {
                sink.reload(Reload::Live, |sink| {
                    sink.flatten(|sink| sink.nested("level", Cycle::describe));
                });
            });
        }
    }
    let payload = std::panic::catch_unwind(|| Description::of_at::<Cycle>("root.sub"))
        .expect_err("a cycle must be refused");
    let message = payload
        .downcast_ref::<String>()
        .expect("the limit formats its message");
    // Two segments of root, then a flattened and a nested level each turn.
    let path = format!("`root.sub{}`", ".level".repeat(15));
    assert!(message.starts_with(&path), "{message}");
}

/// A marker standing in for a `with` module's wire form, as a library would write it.
struct DurationText;

impl terrace_describe::Scalar for DurationText {
    const FORM: terrace_describe::Form = terrace_describe::Form::string("duration")
        .pattern("^[0-9]+(s|m|h)$")
        .examples(&["15m", "1h"]);
}

/// A type that implements `Scalar` for itself, named with a bare `scalar`.
struct Port;

impl terrace_describe::Scalar for Port {
    const FORM: terrace_describe::Form = terrace_describe::Form::integer("port");
}

#[derive(Describe)]
#[expect(dead_code, reason = "the fields exist to be described")]
struct Timeouts {
    /// How long a token lives.
    #[config(scalar_from = "DurationText")]
    ttl: std::time::Duration,
    #[config(scalar, range(min = 1))]
    port: Option<Port>,
    #[config(element_scalar_from = "DurationText")]
    backoff: Vec<std::time::Duration>,
}

#[test]
fn the_derive_records_a_form_for_a_key_and_for_an_element() {
    use terrace_describe::{Form, FormKind};

    let nodes = Description::of::<Timeouts>().nodes;
    assert_eq!(nodes.len(), 3);

    let ttl = field(&nodes[0]);
    assert_eq!(ttl.ty.as_deref(), Some("std::time::Duration"));
    let form = ttl.form.expect("the key reports a form");
    assert_eq!(form.kind, FormKind::String);
    assert_eq!(form.name, "duration");
    assert_eq!(form.pattern, Some("^[0-9]+(s|m|h)$"));
    assert_eq!(form.examples, ["15m", "1h"]);
    assert!(ttl.element.is_none());

    let port = field(&nodes[1]);
    assert_eq!(port.form, Some(Form::integer("port")));
    assert_eq!(port.bounds, Some(Bounds::new().min(Bound::Integer(1))));
    assert!(!port.required);

    let backoff = field(&nodes[2]);
    assert!(backoff.form.is_none());
    assert_eq!(
        backoff.element,
        Some(Shape::Form(
            <DurationText as terrace_describe::Scalar>::FORM
        ))
    );
}

#[test]
fn a_hand_written_description_reports_a_form_through_the_same_calls() {
    struct ByHand;
    impl Describe for ByHand {
        fn describe(sink: &mut Sink) {
            sink.leaf(Leaf::new("ttl").form(terrace_describe::Form::string("duration")));
            sink.repeated(
                Leaf::new("flags").ty("Vec<Flag>"),
                Element::Form(terrace_describe::Form::boolean("flag")),
            );
        }
    }

    let nodes = Description::of::<ByHand>().nodes;
    assert_eq!(
        field(&nodes[0]).form,
        Some(terrace_describe::Form::string("duration"))
    );
    assert_eq!(
        field(&nodes[1]).element,
        Some(Shape::Form(terrace_describe::Form::boolean("flag")))
    );
}
