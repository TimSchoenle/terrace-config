//! The recorder a [`Describe`](trait@crate::Describe) implementation writes into.

use crate::record::{Description, Field, Node, Shape};
use crate::{Form, Leaf, Reload};

/// How many levels [`Sink::nested`] and [`Sink::repeated`] open before deciding the type is cyclic.
///
/// A configuration struct that contains itself has no finite key set, so the choice is between a
/// stack overflow and the panic this limit raises.
pub const MAX_DEPTH: usize = 32;

/// The recorder a [`Describe`](trait@crate::Describe) implementation receives.
///
/// [`Description::of`] constructs one and hands it over.
#[derive(Debug)]
pub struct Sink {
    /// The path segments currently open, innermost last, for the messages of the panics below.
    path: Vec<String>,
    /// How many levels are open above this point. Not `path.len()`: an element's sink starts with
    /// an empty path, and a type whose elements contain itself would otherwise reset the count
    /// every turn and recurse until the stack ran out.
    depth: usize,
    /// What has been reported at the innermost open scope.
    recorded: Description,
    /// Whether the level being described is another type's, merged into by [`Self::flatten`].
    flattened: bool,
}

/// What one element of a container-typed key holds.
///
/// [`Leaf::ty`](field@Leaf::ty) says `Vec<RouteConfig>`, and everything about that spelling except the last word is
/// readable: it is an array, of something. The something is a name, and this crate has no type
/// graph to look a name up in, so the type that *does* know reports it here and [`Sink::repeated`]
/// attaches it to the key.
///
/// Three shapes: a struct of named fields *has* keys, an enum of unit variants *is* a set of values,
/// and a [`Scalar`](crate::Scalar) says what a value looks like on the wire.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Element<'a> {
    /// The element is a type with keys of its own, meaning anything implementing [`Describe`](trait@crate::Describe).
    ///
    /// Pass its `describe`: `Element::Fields(<RouteConfig as Describe>::describe)`. It is run
    /// into a sink of its own, and what comes back becomes one nested object schema rather than
    /// entries in the key list. `#[config(nested)]` inside the element works unchanged, so a
    /// `RouteTarget` under a `RouteConfig` under a `Vec` comes out three levels deep.
    Fields(fn(&mut Sink)),
    /// The element is a fixed set of values, meaning anything implementing [`Values`](crate::Values).
    ///
    /// Pass its variants: `Element::Choice(<Severity as Values>::VARIANTS)`. The same schema
    /// `#[config(values)]` produces for a key, one level down.
    ///
    /// **A derived list says what the derive says, which is `serde`'s default wire form.** A type
    /// whose `Deserialize` is not the derived one, typically `#[serde(try_from = "String")]` over a
    /// case-insensitive `FromStr`, accepts spellings that are not in this list, and a schema
    /// listing only the variants would reject a file the loader takes. That is the one thing this
    /// crate will not publish, so do not describe such an element: `#[config(skip)]` the key, or
    /// spell out what the `Deserialize` accepts with `#[config(element_values("…", "…"))]`, which
    /// asks nothing of the type at all.
    Choice(&'a [&'a str]),
    /// The element has a wire form its type token cannot say, meaning what a [`Scalar`](crate::Scalar)
    /// publishes.
    ///
    /// Pass its form: `Element::Form(<DurationText as Scalar>::FORM)`. It wins over whatever the
    /// element's type spelling would say, as [`Leaf::form`](field@Leaf::form) does for a key.
    Form(Form),
}

impl Element<'_> {
    fn record(self, depth: usize) -> Shape {
        match self {
            Self::Choice(variants) => Shape::Choice(owned(variants)),
            Self::Form(form) => Shape::Form(form),
            Self::Fields(describe) => {
                Shape::Fields(Sink::record(Vec::new(), depth, false, describe))
            }
        }
    }
}

impl Sink {
    pub(crate) fn at(root: &str) -> Self {
        let path: Vec<String> = root
            .split('.')
            .filter(|segment| !segment.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        Self {
            depth: path.len(),
            path,
            recorded: Description::default(),
            flattened: false,
        }
    }

    pub(crate) fn finish(self) -> Description {
        self.recorded
    }

    /// Reports one key at the current level.
    ///
    /// Two keys with one path are not refused here: `terrace-config` refuses them when it reads
    /// the description, because only it decides the paths they end up at.
    pub fn leaf(&mut self, leaf: Leaf<'_>) {
        self.field(leaf, None);
    }

    /// Reports one key whose value is a container, with what one element of it holds.
    ///
    /// **It adds one key and no more.** An element has no path, since an array index is not a key
    /// segment, so the element's own fields become a nested schema and never keys.
    ///
    /// # Panics
    /// As [`Self::nested`]: an element type holding a container of itself is cyclic in the same way
    /// as a field of itself.
    pub fn repeated(&mut self, leaf: Leaf<'_>, element: Element<'_>) {
        assert!(
            self.depth < MAX_DEPTH,
            "`{}` nests more than {MAX_DEPTH} levels deep. A configuration type whose elements \
             contain itself has no finite shape to describe.",
            self.path_of(leaf.name)
        );
        let shape = element.record(self.depth + 1);
        self.field(leaf, Some(shape));
    }

    /// Reports that the type described at this level refuses a key it did not declare, which is
    /// what `#[serde(deny_unknown_fields)]` does to the deserialiser.
    ///
    /// Ignored inside [`Self::flatten`], where the level is not this type's to close.
    pub fn deny_unknown_fields(&mut self) {
        if !self.flattened {
            self.recorded.nodes.push(Node::DenyUnknownFields);
        }
    }

    /// Reports every key `describe` reports as taking `class` when the configuration is reloaded.
    ///
    /// Scopes nest, and an explicit [`Reload::Restart`] anywhere on the path wins, over a `live`
    /// opened before it and one opened after it alike: nearest-wins would let a `live` silently
    /// override a `restart`, which is the direction in which a change is never applied.
    pub fn reload(&mut self, class: Reload, describe: impl FnOnce(&mut Self)) {
        let inner = self.scope(describe);
        self.recorded.nodes.push(Node::Reload(class, inner));
    }

    /// Reports every key `describe` reports as one no layer has to supply.
    ///
    /// [`Leaf::required`](field@Leaf::required) is a property of the field inside its own type, and
    /// a type does not know where it is used. This is how a parent that can leave the whole section
    /// out says so. Scopes nest, and an element starts outside all of them: its fields are required
    /// of each element that is there, not of the key holding them.
    pub fn optional(&mut self, describe: impl FnOnce(&mut Self)) {
        let inner = self.scope(describe);
        self.recorded.nodes.push(Node::Optional(inner));
    }

    /// Reports a subtree under `segment`.
    ///
    /// # Panics
    /// If nesting exceeds [`MAX_DEPTH`] levels, which means the type contains itself and has no
    /// finite set of keys to report.
    pub fn nested(&mut self, segment: &str, describe: impl FnOnce(&mut Self)) {
        assert!(
            self.depth < MAX_DEPTH,
            "`{}` nests more than {MAX_DEPTH} levels deep. A configuration type that contains \
             itself has no finite set of keys.",
            self.path.join(".")
        );
        let mut path = self.path.clone();
        path.push(segment.to_owned());
        let inner = Self::record(path, self.depth + 1, false, describe);
        self.recorded
            .nodes
            .push(Node::Nested(segment.to_owned(), inner));
    }

    /// Reports another type's keys at the current level, which is what `#[serde(flatten)]` reads.
    ///
    /// serde offers a flattened type only the keys it names, so its
    /// [`deny_unknown_fields`](Self::deny_unknown_fields) refuses nothing and does not close the
    /// level it is merged into. A level it nests is still its own.
    ///
    /// # Panics
    /// As [`Self::nested`]: a type flattened into itself is cyclic too.
    pub fn flatten(&mut self, describe: impl FnOnce(&mut Self)) {
        assert!(
            self.depth < MAX_DEPTH,
            "`{}` nests more than {MAX_DEPTH} levels deep. A configuration type that contains \
             itself has no finite set of keys.",
            self.path.join(".")
        );
        let inner = Self::record(self.path.clone(), self.depth + 1, true, describe);
        self.recorded.nodes.extend(inner.nodes);
    }

    /// Runs `describe` at the level that is open and returns what it reported.
    fn scope(&self, describe: impl FnOnce(&mut Self)) -> Description {
        Self::record(self.path.clone(), self.depth, self.flattened, describe)
    }

    /// Runs `describe` in a sink of its own and returns what it reported.
    ///
    /// Not in the caller's sink: an implementation may catch a panic of `describe` and go on
    /// reporting, and then has to find its record, path, depth and flattening as they were.
    fn record(
        path: Vec<String>,
        depth: usize,
        flattened: bool,
        describe: impl FnOnce(&mut Self),
    ) -> Description {
        let mut sink = Self {
            path,
            depth,
            recorded: Description::default(),
            flattened,
        };
        describe(&mut sink);
        sink.finish()
    }

    fn field(&mut self, leaf: Leaf<'_>, element: Option<Shape>) {
        self.recorded.nodes.push(Node::Field(Box::new(Field {
            name: leaf.name.to_owned(),
            docs: leaf.docs.to_owned(),
            ty: leaf.ty.map(str::to_owned),
            values: owned(leaf.values.unwrap_or_default()),
            bounds: leaf.bounds,
            form: leaf.form,
            aliases: owned(leaf.aliases),
            note: leaf.note.map(str::to_owned),
            required: leaf.required,
            secret: leaf.secret,
            element,
        })));
    }

    fn path_of(&self, name: &str) -> String {
        let mut path = self.path.join(".");
        if !path.is_empty() {
            path.push('.');
        }
        path.push_str(name);
        path
    }
}

fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().copied().map(str::to_owned).collect()
}
