//! Wire forms: what a library-supplied `Form` publishes, and the checks it is held to.

#![cfg(feature = "schema")]
#![expect(dead_code, reason = "fixtures are read by the derive, not at runtime")]

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use terrace_config::Terrace;
use terrace_config::schema::{
    App, Bound, Bounds, Describe, Element, Form, Key, Leaf, Scalar, Schema, Sink, TextForm,
};

/// A `with` module as a library ships one, with the marker publishing its wire form beside it.
mod secs {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serializer};
    use terrace_config::schema::{Form, Scalar};

    /// Whole seconds, written `15s`.
    pub(crate) struct Text;

    impl Scalar for Text {
        const FORM: Form = Form::string("duration")
            .pattern("^[0-9]+s$")
            .examples(&["15s", "90s"]);
    }

    pub(crate) fn serialize<S: Serializer>(
        value: &Duration,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&format!("{}s", value.as_secs()))
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Duration, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.strip_suffix('s')
            .and_then(|digits| digits.parse().ok())
            .map(Duration::from_secs)
            .ok_or_else(|| serde::de::Error::custom("expected whole seconds, as in `15s`"))
    }
}

/// A count of workers, read as an integer.
struct Workers;

impl Scalar for Workers {
    const FORM: Form = Form::integer("workers").examples(&["4"]);
}

/// A flag read from a boolean.
struct Toggle;

impl Scalar for Toggle {
    const FORM: Form = Form::boolean("toggle");
}

#[derive(Deserialize, Serialize, Describe)]
struct Timeouts {
    /// How long a token lives.
    #[serde(with = "secs", default = "default_ttl")]
    #[config(scalar_from = "secs::Text")]
    ttl: Duration,
    /// How many workers serve requests.
    #[serde(default = "default_workers")]
    #[config(scalar_from = "Workers", range(min = 1, max = 64))]
    workers: u32,
    /// Whether the feature is on.
    #[config(scalar_from = "Toggle")]
    enabled: bool,
}

fn default_ttl() -> Duration {
    Duration::from_mins(15)
}

fn default_workers() -> u32 {
    4
}

fn schema<T: Describe>() -> Schema {
    Terrace::new("T_").schema::<T>()
}

fn key<'a>(schema: &'a Schema, path: &str) -> &'a Key {
    schema
        .keys
        .iter()
        .find(|key| key.path == path)
        .unwrap_or_else(|| panic!("`{path}` is described"))
}

#[test]
fn a_string_form_publishes_its_type_pattern_and_examples() {
    let schema = schema::<Timeouts>();
    let ttl = key(&schema, "ttl");

    assert_eq!(
        ttl.constraint,
        Some(json!({"type": "string", "pattern": "^[0-9]+s$", "examples": ["15s", "90s"]}))
    );
    // The form's name, not the Rust type the operator never writes.
    assert_eq!(ttl.ty.as_deref(), Some("duration"));
    // A deserialiser that parses can refuse, so the text is not "anything".
    assert_eq!(ttl.text_form, TextForm::Unknown);
    assert_eq!(ttl.text_constraint, None);
}

/// A form wins over a spelling the crate recognises, because `with` changes the wire form of a
/// type the spelling names: `workers: u32` would otherwise carry `maximum: 4294967295`.
#[test]
fn an_integer_form_wins_over_the_spelling_and_takes_the_range() {
    let schema = schema::<Timeouts>();
    let workers = key(&schema, "workers");

    assert_eq!(
        workers.constraint,
        Some(json!({"type": "integer", "minimum": 1, "maximum": 64, "examples": [4]}))
    );
    assert_eq!(workers.ty.as_deref(), Some("workers"));
    assert_eq!(workers.text_form, TextForm::Integer);
    assert_eq!(
        workers.text_constraint,
        Some(json!({"type": "string", "pattern": r"^\s*[-+]?[0-9]+\s*$"}))
    );
}

#[test]
fn a_boolean_form_reads_its_text_as_a_boolean() {
    let schema = schema::<Timeouts>();
    let enabled = key(&schema, "enabled");

    assert_eq!(enabled.constraint, Some(json!({"type": "boolean"})));
    assert_eq!(enabled.text_form, TextForm::Boolean);
}

#[test]
fn every_rendering_shows_the_form() {
    let schema = schema::<Timeouts>()
        .with_defaults_from(&Timeouts {
            ttl: default_ttl(),
            workers: default_workers(),
            enabled: false,
        })
        .expect("the defaults serialise");

    let markdown = schema.to_markdown();
    assert!(markdown.contains("`duration`"), "{markdown}");

    let document: Json =
        serde_json::from_str(&schema.to_json_schema().expect("the schema renders")).expect("JSON");
    let ttl = &document["properties"]["ttl"];
    assert_eq!(ttl["pattern"], json!("^[0-9]+s$"));
    assert_eq!(ttl["examples"], json!(["15s", "90s"]));
    assert_eq!(ttl["default"], json!("900s"));

    let toml = schema.to_toml_example();
    assert!(toml.contains("# Type: duration"), "{toml}");
    assert!(toml.contains(r#"ttl = "900s""#), "{toml}");
}

/// With no default observed, the example file shows the form's first example rather than a
/// placeholder of the right shape.
#[test]
fn the_example_file_writes_the_first_example_where_there_is_no_default() {
    let toml = schema::<Timeouts>().to_toml_example();
    assert!(toml.contains(r#"ttl = "15s""#), "{toml}");
    assert!(toml.contains("workers = 4"), "{toml}");
    assert!(toml.contains("enabled = false"), "{toml}");
}

/// The self-test a form carries: a default the library's own formatter wrote has to satisfy the
/// library's own pattern, or the contract is refused.
#[test]
fn a_default_the_pattern_refuses_stops_the_contract() {
    struct Minutes;
    impl Scalar for Minutes {
        const FORM: Form = Form::string("duration").pattern("^[0-9]+m$");
    }

    #[derive(Serialize, Describe)]
    struct Disagreeing {
        #[serde(with = "secs", default = "default_ttl")]
        #[config(scalar_from = "Minutes")]
        ttl: Duration,
    }

    let error = schema::<Disagreeing>()
        .with_defaults_from(&Disagreeing {
            ttl: Duration::from_mins(1),
        })
        .expect("the defaults serialise")
        .into_contract(App::new("app").version("1.0.0"))
        .build()
        .expect_err("the default fails the form");
    assert!(error.to_string().contains("`ttl`"), "{error}");
}

#[derive(Describe)]
struct Backoff {
    /// Delays between retries.
    #[config(element_scalar_from = "secs::Text")]
    delays: Vec<u64>,
    /// Retry budgets per route.
    #[config(element_scalar_from = "Workers", range(min = 1))]
    budgets: std::collections::BTreeMap<String, u32>,
}

/// An element's form lands where the walk stops, and wins over the spelling there too.
#[test]
fn an_element_form_lands_inside_the_container_and_wins() {
    let schema = schema::<Backoff>();

    let delays = key(&schema, "delays");
    assert_eq!(
        delays.constraint,
        Some(json!({
            "type": "array",
            "items": {"type": "string", "pattern": "^[0-9]+s$", "examples": ["15s", "90s"]}
        }))
    );
    assert_eq!(delays.ty.as_deref(), Some("Vec<u64>"));
    assert_eq!(delays.text_form, TextForm::Structured);

    let budgets = key(&schema, "budgets");
    assert_eq!(
        budgets.constraint,
        Some(json!({
            "type": "object",
            "additionalProperties": {"type": "integer", "minimum": 1, "examples": [4]}
        }))
    );
}

/// The checks only `terrace-config` can make, each naming the key.
fn described(form: Form, bounds: Option<Bounds>) {
    struct One;
    thread_local! {
        static FORM: std::cell::Cell<Option<(Form, Option<Bounds>)>> = const { std::cell::Cell::new(None) };
    }
    impl Describe for One {
        fn describe(sink: &mut Sink) {
            let (form, bounds) = FORM.get().expect("set by the test");
            let mut leaf = Leaf::new("value").form(form);
            if let Some(bounds) = bounds {
                leaf = leaf.bounds(bounds);
            }
            sink.leaf(leaf);
        }
    }
    FORM.set(Some((form, bounds)));
    let _ = schema::<One>();
}

#[test]
#[should_panic(
    expected = "`value` is bounded with `#[config(range(…))]`, and its form `duration` is a string"
)]
fn a_range_on_a_string_form_is_refused() {
    described(
        Form::string("duration"),
        Some(Bounds::new().min(Bound::Integer(1))),
    );
}

#[test]
#[should_panic(expected = "lies outside the portable subset")]
fn a_pattern_outside_the_portable_subset_is_refused() {
    described(Form::string("duration").pattern(r"^\d+s$"), None);
}

#[test]
#[should_panic(expected = "a pattern constrains a string only")]
fn a_pattern_on_a_number_is_refused() {
    described(Form::integer("count").pattern("^[0-9]+$"), None);
}

#[test]
#[should_panic(expected = "its example `15m` does not satisfy it")]
fn an_example_the_pattern_refuses_is_refused() {
    described(
        Form::string("duration")
            .pattern("^[0-9]+s$")
            .examples(&["15m"]),
        None,
    );
}

#[test]
#[should_panic(expected = "its example `four` is not a valid integer literal")]
fn an_example_of_the_wrong_kind_is_refused() {
    described(Form::integer("count").examples(&["four"]), None);
}

/// An example outside a range the key states is as much a contradiction as one outside the
/// pattern.
#[test]
#[should_panic(expected = "its example `0` does not satisfy it")]
fn an_example_outside_the_range_is_refused() {
    described(
        Form::integer("count").examples(&["0"]),
        Some(Bounds::new().min(Bound::Integer(1))),
    );
}

/// A hand-written description reporting a fixed set and a form gets the set, as it does with an
/// element.
#[test]
fn a_fixed_set_wins_over_a_form_in_a_hand_written_description() {
    struct Both;
    impl Describe for Both {
        fn describe(sink: &mut Sink) {
            sink.leaf(
                Leaf::new("level")
                    .values(&["info", "warn"])
                    .form(Form::string("level")),
            );
        }
    }
    let schema = schema::<Both>();
    assert_eq!(
        schema.keys[0].constraint,
        Some(json!({"type": "string", "enum": ["info", "warn"]}))
    );
    assert_eq!(schema.keys[0].text_form, TextForm::Choice);
}

/// A hand-written description reaches the element form through `Sink::repeated`.
#[test]
fn a_hand_written_element_form_is_read() {
    struct ByHand;
    impl Describe for ByHand {
        fn describe(sink: &mut Sink) {
            sink.repeated(
                Leaf::new("flags").ty("Vec<String>"),
                Element::Form(Form::boolean("flag")),
            );
        }
    }
    let schema = schema::<ByHand>();
    assert_eq!(
        schema.keys[0].constraint,
        Some(json!({"type": "array", "items": {"type": "boolean"}}))
    );
}
