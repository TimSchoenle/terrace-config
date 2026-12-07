//! The forms as a library uses them, through the derive.

use std::time::Duration;

use terrace_describe::{Describe, Description, FormKind, Node, Scalar};
use terrace_scalars::{DurationText, UrlText, duration};

#[derive(Describe)]
#[expect(dead_code, reason = "the fields exist to be described")]
struct Settings {
    /// How long a token lives.
    #[config(scalar_from = "terrace_scalars::DurationText")]
    ttl: Duration,
    /// Where the service is reached.
    #[config(scalar_from = "terrace_scalars::UrlText")]
    origin: String,
}

#[test]
fn the_derive_records_both_forms() {
    let nodes = Description::of::<Settings>().nodes;
    let forms: Vec<_> = nodes
        .iter()
        .map(|node| match node {
            Node::Field(field) => field.form.expect("the field reports a form"),
            other => panic!("expected a field, found {other:?}"),
        })
        .collect();
    assert_eq!(forms, [DurationText::FORM, UrlText::FORM]);
    assert!(
        forms
            .iter()
            .all(|form| form.kind == FormKind::String && form.pattern.is_none_or(|p| !p.is_empty()))
    );
}

#[test]
fn every_published_duration_example_parses() {
    let form = DurationText::FORM;
    assert_eq!(form.name, "duration");
    assert_ne!(form.examples, [] as [&str; 0]);
    let pattern = regex::Regex::new(form.pattern.expect("a pattern")).expect("compiles");
    for example in form.examples {
        assert!(
            duration::parse(example).is_ok(),
            "`{example}` does not parse"
        );
        assert!(pattern.is_match(example), "`{example}` fails the pattern");
    }
}
