//! Conditions between the fields of a struct, as a typed vocabulary rather than a schema fragment.
//!
//! Some rules relate one field to another: a legal document is hosted *or* external, never both and
//! never neither; a consent requirement other than `none` needs a version. JSON Schema says these
//! with `oneOf` and `if`/`then`, and a raw fragment could say them, along with anything else,
//! including something that widens what the type stated. [`Condition`] is the closed set of shapes
//! a refinement may publish instead: each is checked against the struct it is stated on, and each
//! has a readable form every rendering shows.
//!
//! A condition published by [`Refinement::Holds`](crate::Refinement::Holds) is a conjunct added to
//! what the type stated, so it can only tighten. Whether it describes the runtime check *exactly*
//! is the publisher's to get right. What terrace-config guarantees is that it names only fields the
//! struct declares, and asks of each only what that field's type can answer.

use serde_json::{Number, Value as Json};

/// One condition on the fields of a struct.
///
/// A field is named by its path **relative to the struct the condition is stated on**, dotted
/// through nested structs: `url`, or `consent.requirement`. Every segment must be a field the
/// struct declares.
///
/// "Set" means what the loader means by it: the field is present in the document. A field whose
/// type is `Option<T>` and holds `None` is absent, and one holding a value is present. A document
/// cannot spell a present `None`, since the field's own constraint does not admit `null`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Condition {
    /// The field is set.
    Present(String),
    /// The field is not set.
    Absent(String),
    /// The field is set and not empty: a map or struct with at least one entry, a sequence with at
    /// least one item, a string with at least one character.
    NonEmpty(String),
    /// The field is not set, or set and empty: the negation of [`Self::NonEmpty`].
    Empty(String),
    /// The field is set and equal to the value.
    Equals(String, Json),
    /// The field is set and not equal to the value.
    NotEquals(String, Json),
    /// The field is set and a number strictly above the bound.
    Above(String, Number),
    /// The field is set and a string matching the pattern, which lies inside the portable subset.
    Matches(String, String),
    /// Every condition holds.
    All(Vec<Condition>),
    /// Exactly one condition holds.
    ExactlyOne(Vec<Condition>),
    /// Whenever the first holds, so does the second. The second may itself be a `When`, or an
    /// [`Self::All`] holding one, which is how a rule that only applies under another is said.
    When(Box<Condition>, Box<Condition>),
}

impl Condition {
    /// [`Self::Present`].
    #[must_use]
    pub fn present(field: impl Into<String>) -> Self {
        Self::Present(field.into())
    }

    /// [`Self::Absent`].
    #[must_use]
    pub fn absent(field: impl Into<String>) -> Self {
        Self::Absent(field.into())
    }

    /// [`Self::NonEmpty`].
    #[must_use]
    pub fn non_empty(field: impl Into<String>) -> Self {
        Self::NonEmpty(field.into())
    }

    /// [`Self::Empty`].
    #[must_use]
    pub fn empty(field: impl Into<String>) -> Self {
        Self::Empty(field.into())
    }

    /// [`Self::Equals`].
    #[must_use]
    pub fn equals(field: impl Into<String>, value: impl Into<Json>) -> Self {
        Self::Equals(field.into(), value.into())
    }

    /// [`Self::NotEquals`].
    #[must_use]
    pub fn not_equals(field: impl Into<String>, value: impl Into<Json>) -> Self {
        Self::NotEquals(field.into(), value.into())
    }

    /// [`Self::Above`].
    #[must_use]
    pub fn above(field: impl Into<String>, bound: impl Into<Number>) -> Self {
        Self::Above(field.into(), bound.into())
    }

    /// [`Self::Matches`].
    #[must_use]
    pub fn matches(field: impl Into<String>, pattern: impl Into<String>) -> Self {
        Self::Matches(field.into(), pattern.into())
    }

    /// [`Self::All`].
    #[must_use]
    pub fn all(conditions: impl IntoIterator<Item = Self>) -> Self {
        Self::All(conditions.into_iter().collect())
    }

    /// [`Self::ExactlyOne`].
    #[must_use]
    pub fn exactly_one(conditions: impl IntoIterator<Item = Self>) -> Self {
        Self::ExactlyOne(conditions.into_iter().collect())
    }

    /// [`Self::When`].
    #[must_use]
    pub fn when(condition: Self, then: Self) -> Self {
        Self::When(Box::new(condition), Box::new(then))
    }
}
