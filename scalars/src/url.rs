//! The URL form.

use terrace_describe::{Form, Scalar};

/// The form of a URL field, for `#[config(scalar_from = "terrace_scalars::UrlText")]`.
///
/// Only a form: the field's own type (such as `url::Url`) parses the string. The form carries no
/// pattern, because a pattern that accepted exactly what a URL parser accepts would be longer
/// than the parser, and one that did not would refuse some valid URLs or accept some invalid ones.
#[derive(Debug, Clone, Copy)]
pub struct UrlText;

impl Scalar for UrlText {
    const FORM: Form = Form::string("url").examples(&["https://app.example.com"]);
}
