//! What a [`Sink`] recorded: plain data, for `terrace-config` to interpret.

use crate::{Bounds, Describe, Form, Reload, Sink};

/// Everything a type reported, in the order it reported it.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub struct Description {
    /// What was reported at this level.
    pub nodes: Vec<Node>,
}

impl Description {
    /// What `T` reports about itself.
    ///
    /// # Panics
    /// If `T` contains itself, as [`Sink::nested`] and [`Sink::repeated`].
    #[must_use]
    pub fn of<T: Describe + ?Sized>() -> Self {
        Self::of_at::<T>("")
    }

    /// What `T` reports about itself when it sits at the dotted path `root`.
    ///
    /// The segments of `root` count towards the nesting limit and are named in its panics. They
    /// are not part of the result.
    ///
    /// # Panics
    /// As [`Self::of`].
    #[must_use]
    pub fn of_at<T: Describe + ?Sized>(root: &str) -> Self {
        let mut sink = Sink::at(root);
        T::describe(&mut sink);
        sink.finish()
    }
}

/// One thing a type reported.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Node {
    /// One key, from [`Sink::leaf`] or [`Sink::repeated`].
    Field(Box<Field>),
    /// A subtree under a path segment, from [`Sink::nested`].
    Nested(String, Description),
    /// Keys no layer has to supply, from [`Sink::optional`].
    Optional(Description),
    /// Keys taking a reload class, from [`Sink::reload`].
    Reload(Reload, Description),
    /// The level refuses a key it did not declare, from [`Sink::deny_unknown_fields`].
    DenyUnknownFields,
}

/// One key: a [`Leaf`](crate::Leaf) with its text owned, and what its elements hold.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Field {
    /// [`Leaf::name`](field@crate::Leaf::name).
    pub name: String,
    /// [`Leaf::docs`](field@crate::Leaf::docs).
    pub docs: String,
    /// [`Leaf::ty`](field@crate::Leaf::ty).
    pub ty: Option<String>,
    /// [`Leaf::values`](field@crate::Leaf::values), empty when there were none.
    pub values: Vec<String>,
    /// [`Leaf::bounds`](field@crate::Leaf::bounds).
    pub bounds: Option<Bounds>,
    /// [`Leaf::form`](field@crate::Leaf::form).
    pub form: Option<Form>,
    /// [`Leaf::aliases`](field@crate::Leaf::aliases).
    pub aliases: Vec<String>,
    /// [`Leaf::note`](field@crate::Leaf::note).
    pub note: Option<String>,
    /// [`Leaf::required`](field@crate::Leaf::required), before any enclosing [`Node::Optional`] is
    /// taken into account.
    pub required: bool,
    /// [`Leaf::secret`](field@crate::Leaf::secret).
    pub secret: bool,
    /// What one element holds, when the key was reported through [`Sink::repeated`].
    pub element: Option<Shape>,
}

/// What one element of a container-typed key holds, from an [`Element`](crate::Element).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Shape {
    /// The element has keys of its own.
    Fields(Description),
    /// The element is one of a fixed set of values.
    Choice(Vec<String>),
    /// The element has this wire form.
    Form(Form),
}
