//! One key, as a [`Describe`](trait@crate::Describe) implementation reports it.

use crate::Form;

/// One end of the range a numeric key accepts, in the form it was written.
///
/// Two variants rather than one `f64`, because an `f64` holds only the integers below 2^53
/// exactly. A bound that arrived rounded would be a *different* number than the one the field
/// takes, which is the same reason this crate declines to publish `u64::MAX` as a `maximum`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Bound {
    /// Written as an integer literal, as in `min = 0`.
    Integer(i64),
    /// Written as a floating-point literal, as in `max = 1.0`.
    Fractional(f64),
}

/// The interval a numeric key accepts, from `#[config(range(...))]`.
///
/// A type says what a value *is*; this says which of those values the service will take.
/// `sample_rate: f32` publishes `{"type": "number"}` and nothing more, so every consumer that
/// knows the value is a fraction has been writing `minimum: 0` and `maximum: 1` itself.
///
/// The bounds land where the reading of [`Leaf::ty`] stops: on the field's own type for a scalar,
/// and on the *element* for a container of numbers, because a `minimum` on a `Vec` would mean
/// nothing and `Vec<f32>` bounds what is in the vector. That is the position [`Element`](crate::Element) fills for
/// a container of structs, reached by the same walk and for the same reason.
///
/// **Narrowing only.** A bound looser than the one the type already justifies is dropped rather
/// than published: `minimum` is one keyword, so `max = 100_000` on a `u16` would *replace* the
/// exact `65535` rather than sit beside it, and the schema would then accept a file the loader
/// refuses. A bound on a spelling this crate recognises as something other than a number is dropped
/// for the matching reason: there is nothing there for it to mean. A spelling it recognises as
/// *nothing* keeps it, because a newtype over an `f32` is the case the annotation exists for.
// No `Eq`: a bound can be a float, and a float is not reflexively equal to
// itself.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct Bounds {
    /// The smallest accepted value, from `min = …` or `exclusive_min = …`.
    pub min: Option<Bound>,
    /// The largest accepted value, from `max = …` or `exclusive_max = …`.
    pub max: Option<Bound>,
    /// Whether [`Self::min`] is itself outside the accepted range, which publishes
    /// `exclusiveMinimum` in place of `minimum`.
    pub min_exclusive: bool,
    /// Whether [`Self::max`] is itself outside the accepted range, which publishes
    /// `exclusiveMaximum` in place of `maximum`.
    pub max_exclusive: bool,
}

impl Bounds {
    /// No bound at either end.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            min: None,
            max: None,
            min_exclusive: false,
            max_exclusive: false,
        }
    }

    /// Sets the smallest accepted value.
    #[must_use]
    pub const fn min(mut self, bound: Bound) -> Self {
        self.min = Some(bound);
        self.min_exclusive = false;
        self
    }

    /// Sets the lower end, itself outside the range.
    #[must_use]
    pub const fn exclusive_min(mut self, bound: Bound) -> Self {
        self.min = Some(bound);
        self.min_exclusive = true;
        self
    }

    /// Sets the largest accepted value.
    #[must_use]
    pub const fn max(mut self, bound: Bound) -> Self {
        self.max = Some(bound);
        self.max_exclusive = false;
        self
    }

    /// Sets the upper end, itself outside the range.
    #[must_use]
    pub const fn exclusive_max(mut self, bound: Bound) -> Self {
        self.max = Some(bound);
        self.max_exclusive = true;
        self
    }
}

/// One documented key, as the derive reports it.
///
/// This is what a `///` comment and a `#[config(...)]` attribute survive as. The derive always
/// supplies string literals, which are `&'static str`; the lifetime is borrowed rather than
/// `'static` because [`Sink::leaf`](crate::Sink::leaf) copies every field into a [`String`] on the way in, so
/// demanding `'static` would buy nothing and would stop a hand-written [`Describe`](trait@crate::Describe), such as a test
/// harness or a fuzz oracle, from reporting keys it computed at runtime.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Leaf<'a> {
    /// The key's own segment after `rename`/`rename_all`, not the full path.
    pub name: &'a str,
    /// The `///` comment, dedented, newlines preserved. Empty when there was none.
    pub docs: &'a str,
    /// The field's type as written, with any `Option<…>` stripped.
    pub ty: Option<&'a str>,
    /// The fixed set of values the key accepts, from `#[config(values)]` or its literal form.
    pub values: Option<&'a [&'a str]>,
    /// The interval the key's number must fall in, from `#[config(range(...))]`. See [`Bounds`]
    /// for where it lands and what is dropped rather than published.
    pub bounds: Option<Bounds>,
    /// The value's wire form, from `#[config(scalar)]` or `#[config(scalar_from = "…")]`.
    ///
    /// It describes the whole value and wins over what [`Self::ty`](field@Self::ty) would say,
    /// because a `#[serde(with = "…")]` changes the wire form even of a type whose spelling is
    /// recognised: a `u64` read through a duration parser is a string.
    pub form: Option<Form>,
    /// Extra key names `serde` also accepts, from `#[serde(alias = "…")]`.
    pub aliases: &'a [&'a str],
    /// A `#[config(note = "…")]` annotation, reported *alongside* the observed default rather
    /// than in place of it. The prose says what the value means; the value itself is observed.
    pub note: Option<&'a str>,
    /// Whether loading fails when nothing supplies this key.
    pub required: bool,
    /// Whether the value is secret, and so must never be rendered.
    pub secret: bool,
}

impl<'a> Leaf<'a> {
    /// An optional, undocumented key called `name`.
    #[must_use]
    pub const fn new(name: &'a str) -> Self {
        Self {
            name,
            docs: "",
            ty: None,
            values: None,
            bounds: None,
            form: None,
            aliases: &[],
            note: None,
            required: false,
            secret: false,
        }
    }

    /// Sets [`Self::docs`](field@Self::docs).
    #[must_use]
    pub const fn docs(mut self, docs: &'a str) -> Self {
        self.docs = docs;
        self
    }

    /// Sets [`Self::ty`](field@Self::ty).
    #[must_use]
    pub const fn ty(mut self, ty: &'a str) -> Self {
        self.ty = Some(ty);
        self
    }

    /// Sets [`Self::values`](field@Self::values).
    #[must_use]
    pub const fn values(mut self, values: &'a [&'a str]) -> Self {
        self.values = Some(values);
        self
    }

    /// Sets [`Self::bounds`](field@Self::bounds).
    #[must_use]
    pub const fn bounds(mut self, bounds: Bounds) -> Self {
        self.bounds = Some(bounds);
        self
    }

    /// Sets [`Self::form`](field@Self::form).
    #[must_use]
    pub const fn form(mut self, form: Form) -> Self {
        self.form = Some(form);
        self
    }

    /// Sets [`Self::aliases`](field@Self::aliases).
    #[must_use]
    pub const fn aliases(mut self, aliases: &'a [&'a str]) -> Self {
        self.aliases = aliases;
        self
    }

    /// Sets [`Self::note`](field@Self::note).
    #[must_use]
    pub const fn note(mut self, note: &'a str) -> Self {
        self.note = Some(note);
        self
    }

    /// Sets [`Self::required`](field@Self::required).
    #[must_use]
    pub const fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Sets [`Self::secret`](field@Self::secret).
    #[must_use]
    pub const fn secret(mut self, secret: bool) -> Self {
        self.secret = secret;
        self
    }
}
