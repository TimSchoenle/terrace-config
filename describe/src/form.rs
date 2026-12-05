//! A value's wire form, for a key whose type token cannot say what it is.

/// What kind of value a [`Form`] describes, as JSON Schema's `type` names it.
///
/// `#[non_exhaustive]` so that a kind can be added without a breaking release. A consumer that
/// meets a kind it does not know publishes nothing for the key and says that it did, which is the
/// degradation rule in `spec/v1/FORMAT.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FormKind {
    /// A string, optionally held to a [`Form::pattern`].
    String,
    /// A whole number.
    Integer,
    /// Any number.
    Number,
    /// `true` or `false`.
    Boolean,
}

/// What a value looks like on the wire, as the code that (de)serialises it publishes it.
///
/// A key's wire form is decided by its `Deserialize`, not by its Rust type.
/// `#[serde(with = "humantime_serde")]` makes a `Duration` field a string like `"15m"`, and a derive
/// that sees only tokens cannot learn that. A `Form` is how the crate owning that deserialiser says
/// it once, through [`Scalar`], so every field using it can point at it with
/// `#[config(scalar_from = "…")]`.
///
/// Built with `const fn`s, so it can be the value of [`Scalar::FORM`]:
///
/// ```
/// use terrace_describe::{Form, Scalar};
///
/// /// Durations as `tessera_core::duration` reads them: `15m`, `1h 30m`.
/// pub struct DurationText;
///
/// impl Scalar for DurationText {
///     const FORM: Form = Form::string("duration")
///         .pattern("^[0-9]+(ns|us|ms|s|m|h|d)( *[0-9]+(ns|us|ms|s|m|h|d))*$")
///         .examples(&["15m", "1h 30m"]);
/// }
/// ```
///
/// **A form must never be stricter than the deserialiser.** A pattern that refuses a value the
/// deserialiser accepts publishes a schema rejecting a file the loader takes, which is the one
/// thing a description must not do. A pattern may accept more than the deserialiser does; it must
/// never accept less. Like everything else in this crate, a form is recorded and not interpreted:
/// `terrace-config` decides what it means, checks the pattern against the portable subset, and
/// holds every example and the observed default to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Form {
    /// What kind of value it is.
    pub kind: FormKind,
    /// A short display name, such as `duration` or `url`, shown where a reference table shows a
    /// key's type. Display text: a consumer must not read anything into it.
    pub name: &'static str,
    /// A regular expression every accepted string matches, JSON Schema's `pattern`. Only meaningful
    /// for [`FormKind::String`].
    ///
    /// Matched as JSON Schema matches one, unanchored, so a pattern meaning the whole value says so
    /// with `^` and `$`. It must lie inside the portable subset set out in `spec/v1/FORMAT.md`,
    /// under *Portable patterns*, which `terrace-config` enforces.
    pub pattern: Option<&'static str>,
    /// Values a reader can copy, in the order they are best read in. The first is the one a
    /// generated example configuration writes.
    ///
    /// Each is the value's text: for [`FormKind::String`] the string itself, unquoted, as `15m`; for
    /// the other kinds the literal, as `30`, `0.5` or `true`.
    pub examples: &'static [&'static str],
}

impl Form {
    /// A form of `kind` called `name`, with no pattern and no examples.
    #[must_use]
    pub const fn new(kind: FormKind, name: &'static str) -> Self {
        Self {
            kind,
            name,
            pattern: None,
            examples: &[],
        }
    }

    /// A string called `name`.
    #[must_use]
    pub const fn string(name: &'static str) -> Self {
        Self::new(FormKind::String, name)
    }

    /// A whole number called `name`.
    #[must_use]
    pub const fn integer(name: &'static str) -> Self {
        Self::new(FormKind::Integer, name)
    }

    /// A number called `name`.
    #[must_use]
    pub const fn number(name: &'static str) -> Self {
        Self::new(FormKind::Number, name)
    }

    /// A boolean called `name`.
    #[must_use]
    pub const fn boolean(name: &'static str) -> Self {
        Self::new(FormKind::Boolean, name)
    }

    /// Sets [`Self::pattern`](field@Self::pattern).
    #[must_use]
    pub const fn pattern(mut self, pattern: &'static str) -> Self {
        self.pattern = Some(pattern);
        self
    }

    /// Sets [`Self::examples`](field@Self::examples).
    #[must_use]
    pub const fn examples(mut self, examples: &'static [&'static str]) -> Self {
        self.examples = examples;
        self
    }
}

/// A marker whose [`Form`] describes how some (de)serialiser writes a value.
///
/// Implemented by the crate that owns the deserialiser, next to it, and named on a field with
/// `#[config(scalar_from = "…")]`. Not implemented for a foreign type such as `std::time::Duration`:
/// that type has no single wire form, since plain serde writes it as `{secs, nanos}` and every
/// `with` module writes it its own way. The form belongs to the deserialiser, so a local marker
/// type stands in for it, which also keeps the orphan rule out of the way, as `values_from` does
/// for [`Values`](crate::Values).
///
/// A type whose own `Deserialize` has a fixed wire form can implement it for itself and be named
/// with a bare `#[config(scalar)]`.
pub trait Scalar {
    /// What a value looks like on the wire.
    const FORM: Form;
}
