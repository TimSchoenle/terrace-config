//! What a library-supplied [`Form`] means: the constraints it publishes and the checks it is held to.
//!
//! A form arrives from a [`Scalar`](super::Scalar) implementation, through `#[config(scalar_from)]`
//! or a hand-written [`Leaf::form`](super::Leaf::form), and describes a value's wire form as the
//! deserialiser reads it. `terrace-describe` records it and interprets nothing, so this is where it
//! becomes JSON Schema keywords.
//!
//! The rule is the one every constraint in this crate follows: **never publish a keyword that
//! rejects what the loader takes.** A form's pattern is the library's statement of what its
//! deserialiser accepts, and this module cannot check that statement against the deserialiser. It
//! can check everything else: that the pattern lies in the portable subset every consumer reads
//! alike, that it is attached to a kind it can constrain, that every example the library ships
//! satisfies it, and (in [`ContractBuilder::build`](super::ContractBuilder::build), as for every
//! constraint) that the observed default does. A formatter and a pattern that disagree are caught
//! there, at schema time, which is the self-test a form is meant to carry.

use serde_json::{Map, Value as Json, json};

use super::{Bounds, Form, FormKind, TextForm, check, pattern, rust_type};

/// The JSON Schema keywords `form` publishes for the value at `at`, narrowed by `bounds`.
///
/// `type` from the kind, `pattern` for a string form, `examples` when there are any, and the
/// numeric bounds for an integer or number form.
///
/// # Panics
/// When the form cannot be published as stated, naming `at` and the fix: a kind this version does
/// not know, a pattern on a kind that is not a string, a pattern outside the portable subset, bounds
/// on a kind that is not a number, or an example that does not parse as the kind or does not
/// satisfy the form. Each of these is a library's mistake, and publishing around it would either
/// drop a constraint the library stated or publish one the library's own examples contradict.
pub(super) fn constraint(form: &Form, bounds: Option<Bounds>, at: &str) -> Map<String, Json> {
    let name = form.name;
    let kind = kind(form, at);

    let mut schema = Map::new();
    schema.insert("type".to_owned(), json!(kind));

    if let Some(source) = form.pattern {
        assert!(
            form.kind == FormKind::String,
            "`{at}` has the {kind} form `{name}` with a pattern, and a pattern constrains a string \
             only. Drop the pattern, or make the form a string if that is what the value is on the \
             wire."
        );
        if let Err(reason) = pattern::check(source) {
            panic!(
                "`{at}` has the form `{name}`, whose pattern `{source}` lies outside the portable \
                 subset every consumer of a contract reads alike: {reason}"
            );
        }
        schema.insert("pattern".to_owned(), json!(source));
    }

    if bounds.is_some() {
        assert!(
            matches!(form.kind, FormKind::Integer | FormKind::Number),
            "`{at}` is bounded with `#[config(range(…))]`, and its form `{name}` is a {kind}, which \
             has no interval to narrow. A range bounds an integer or number form only: drop the \
             range, or describe the bound in the form's pattern."
        );
    }
    let mut schema = rust_type::bounded(Some(schema), bounds).unwrap_or_default();

    let examples: Vec<Json> = form
        .examples
        .iter()
        .map(|example| parsed(form, example, at))
        .collect();
    for (example, value) in form.examples.iter().zip(&examples) {
        if let check::Verdict::Fails(reason) = check::verdict(&Json::Object(schema.clone()), value)
        {
            panic!(
                "`{at}` has the form `{name}`, and its example `{example}` does not satisfy it: \
                 {reason}. A form whose own examples fail it is a pattern and a formatter that \
                 disagree, and one of them is wrong."
            );
        }
    }
    if !examples.is_empty() {
        schema.insert("examples".to_owned(), Json::Array(examples));
    }
    schema
}

/// What form the unparsed text of an environment variable supplying a key of this form takes.
///
/// A string form is [`TextForm::Unknown`] and not [`TextForm::Text`]. `Text` promises that any text
/// loads, and a form exists precisely because a deserialiser parses the string and can refuse it.
/// Nor is the form's pattern a text constraint: figment's `Env` provider trims and parses before the
/// deserialiser sees anything, so `15` arrives as a number and a duration parser expecting a string
/// refuses it, and a pattern written for the document cannot be turned into a superset of what that
/// layer accepts without knowing what it means. Saying nothing is what is certain.
///
/// An integer and a boolean form are read as the integer and boolean spellings are, because the
/// deserialiser receives exactly what figment parsed. A number form is [`TextForm::Unknown`], as an
/// `f64` is.
pub(super) fn in_text(form: &Form) -> (TextForm, Option<Map<String, Json>>) {
    match form.kind {
        FormKind::Integer => (TextForm::Integer, rust_type::integer_text("i64")),
        FormKind::Boolean => (
            TextForm::Boolean,
            Some(rust_type::one_of(&["true", "false"])),
        ),
        _ => (TextForm::Unknown, None),
    }
}

/// The JSON Schema `type` of a form's kind.
///
/// # Panics
/// For a kind this version does not know. Publishing nothing would read as "any value" in every
/// rendering, and the library stated more than that.
fn kind(form: &Form, at: &str) -> &'static str {
    match form.kind {
        FormKind::String => "string",
        FormKind::Integer => "integer",
        FormKind::Number => "number",
        FormKind::Boolean => "boolean",
        unknown => panic!(
            "`{at}` has the form `{}` of kind {unknown:?}, which this version of terrace-config \
             cannot read",
            form.name
        ),
    }
}

/// One example as the JSON value it stands for.
///
/// # Panics
/// For an example that is not a value of the form's kind.
fn parsed(form: &Form, example: &str, at: &str) -> Json {
    let value = match form.kind {
        FormKind::String => Some(json!(example)),
        FormKind::Integer => example
            .parse::<i64>()
            .map(Json::from)
            .or_else(|_| example.parse::<u64>().map(Json::from))
            .ok(),
        FormKind::Number => example
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Json::Number),
        FormKind::Boolean => match example {
            "true" => Some(json!(true)),
            "false" => Some(json!(false)),
            _ => None,
        },
        _ => None,
    };
    value.unwrap_or_else(|| {
        panic!(
            "`{at}` has the form `{}`, and its example `{example}` is not a valid {} literal. An \
             example is the value's text: a string unquoted, the other kinds as their literal.",
            form.name,
            kind(form, at)
        )
    })
}
