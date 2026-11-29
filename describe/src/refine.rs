//! Constraints a type cannot state, published by the library that checks them.
//!
//! A refinement **tightens and never loosens**. It is a typed enum of tightenings instead of a JSON
//! Schema fragment for that reason: a fragment could widen what the type stated, and nothing
//! downstream could tell.

use std::collections::BTreeSet;

use crate::condition::Condition;

/// The path segment that addresses every element of a map or a sequence.
///
/// An element has no name of its own, because a map's entries are the operator's to choose and a
/// sequence's are counted. A refinement reaching inside one names the element schema all of them
/// share, not any one of them.
pub const ELEMENT: &str = "*";

/// One tightening of a key's constraint, beyond what its type states.
///
/// `#[non_exhaustive]` because the set grows, and every variant has to meet the bar the first one
/// does: it tightens, it is checkable by `Schema::refine` before it is published, and it has a
/// meaning every rendering can show.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refinement {
    /// A map must contain these entries, whatever else it holds.
    ///
    /// Published as JSON Schema's `required` at the map's position in the key's
    /// constraint, unioned with any entries already required. The map
    /// stays open: an entry not named here is still accepted, exactly as the type accepts it.
    ///
    /// An empty set is **accepted and changes nothing**, once the path and the map's shape have
    /// been checked. A library computing its required entries at runtime can legitimately compute
    /// none, and refusing that would make every caller special-case it. Skipping the checks for an
    /// empty set would let a mistyped path through exactly when the set happens to be empty.
    RequiredEntries(BTreeSet<String>),
    /// Every entry name of a map must match this pattern.
    ///
    /// Published as JSON Schema's `propertyNames: {"pattern": …}` at the map's position. The
    /// pattern is matched as JSON Schema matches one, unanchored, so a pattern meaning the whole
    /// name says so with `^` and `$`. It must lie inside the *portable subset*: the constructs
    /// every engine a contract is read by agrees on. `Schema::refine` refuses anything outside
    /// it, naming the construct and the portable spelling. The subset is set out in
    /// `spec/v1/FORMAT.md`, under *Portable patterns*. In short: no `.`, no `\d`, `\w`, `\s` or
    /// `\b`, no lookaround and no lazy repetition. A class naming exactly the characters meant says
    /// the same thing in every engine.
    ///
    /// **The environment folds names to lower case.** A pattern admitting an upper-case name
    /// describes an entry no environment variable can supply, since
    /// `PORTFOLIO_LEGAL__DOCUMENTS__TERMS` arrives as `terms` whatever case it was written in. That
    /// is weaker than the loader, not wrong, because the entry can still be supplied from a file,
    /// so it is published as written. A pattern meant to describe what every layer can supply names
    /// lower-case characters only.
    EntryNames(String),
    /// A string must match this pattern.
    ///
    /// Published as JSON Schema's `pattern` at the string's position: a string-typed key, or a
    /// string inside one's element schema. The same portable subset as [`Self::EntryNames`],
    /// matched the same way. [`Self::non_blank`] is the one pattern common enough, and easy enough
    /// to get wrong, to ship ready-made.
    Pattern(String),
    /// A condition between the fields of a struct must hold.
    ///
    /// Stated on a struct position, in practice the element of a map or sequence of structs such as
    /// `legal.documents.*`, and published as one member of that position's `allOf`: the condition's
    /// JSON Schema, with its readable form as the member's `description`. Every rendering shows
    /// that sentence, and a validator applies the schema. A condition is a conjunct, so it only
    /// tightens.
    ///
    /// [`Condition`] is the vocabulary, and `Schema::refine` checks every field it names against
    /// the struct and every predicate against the field's type. What it cannot check is that the
    /// condition says exactly what the runtime check does. `spec/v1/FORMAT.md`, *Refinements*,
    /// lists the traps a condition meets: an early return in the check that a flat condition would
    /// not share, and a format the check accepts more of than a pattern would.
    Holds(Condition),
}

impl Refinement {
    /// Text holding at least one character that is not white space.
    ///
    /// It is exactly the negation of Rust's `str::trim().is_empty()`.
    ///
    /// The class is Unicode's `White_Space` property, which is what [`char::is_whitespace`] tests.
    /// **`\S` is not a substitute**, and the subset refuses it: ECMA-262's `\s` holds U+FEFF, which
    /// is not `White_Space`, so a pattern of `\S` rejects a value consisting of U+FEFF that
    /// `trim()` leaves non-empty, which makes the contract stricter than the check it describes.
    pub const NON_BLANK: &str = "[^\\t\\n\\u000B\\f\\r \\u0085\\u00A0\\u1680\\u2000-\\u200A\\u2028\\u2029\\u202F\\u205F\\u3000]";

    /// [`Self::RequiredEntries`] from any list of names.
    #[must_use]
    pub fn required_entries<I, S>(entries: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self::RequiredEntries(entries.into_iter().map(Into::into).collect())
    }

    /// [`Self::EntryNames`] from a pattern.
    ///
    /// Checked when it is applied, by `Schema::refine`, where a refusal can name the key it was
    /// meant for.
    #[must_use]
    pub fn entry_names(pattern: impl Into<String>) -> Self {
        Self::EntryNames(pattern.into())
    }

    /// [`Self::Pattern`] from a pattern, checked when it is applied.
    #[must_use]
    pub fn pattern(pattern: impl Into<String>) -> Self {
        Self::Pattern(pattern.into())
    }

    /// [`Self::Pattern`] of [`Self::NON_BLANK`]: the string is not empty and not only white space.
    #[must_use]
    pub fn non_blank() -> Self {
        Self::Pattern(Self::NON_BLANK.to_owned())
    }

    /// [`Self::Holds`].
    #[must_use]
    pub const fn holds(condition: Condition) -> Self {
        Self::Holds(condition)
    }
}

/// A source of refinements: a library whose runtime validation should be published.
///
/// Implemented by whatever owns the check the type cannot state, so the contract and the check
/// cannot drift: the library that refuses to start without an `imprint` document is the one that
/// says so here. Paths are **relative to where the library's configuration is mounted**, which only
/// the host knows. `Schema::refine_with` takes that mount point, so a library never hard-codes
/// it.
///
/// A relative path may be empty, meaning the mount point itself: a library whose whole
/// configuration *is* the map.
///
/// ```
/// use terrace_describe::{Refine, Refinement};
///
/// /// What a legal-pages library would implement: paths relative to wherever it is mounted.
/// struct Legal;
///
/// impl Refine for Legal {
///     fn refinements(&self) -> Vec<(String, Refinement)> {
///         vec![
///             ("documents".to_owned(), Refinement::required_entries(["imprint", "privacy"])),
///             // Every document's text, wherever the map is mounted.
///             ("documents.*".to_owned(), Refinement::non_blank()),
///         ]
///     }
/// }
/// ```
pub trait Refine {
    /// Every refinement this source publishes, as `(path relative to the mount, refinement)`.
    fn refinements(&self) -> Vec<(String, Refinement)>;
}
