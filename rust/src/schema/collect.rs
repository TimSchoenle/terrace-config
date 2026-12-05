//! Reading a [`Description`] into keys.
//!
//! `terrace-describe` records what a type reports and interprets none of it, so everything that
//! decides what a report means (its path, whether it is required, its reload class and what its
//! type says about the values it accepts) is decided here.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value as Json};
use terrace_describe::{Description, Field, Form, Node, Shape};

use super::rust_type::Graft;
use super::{Bounds, ELEMENT, Key, TextForm, form, json_schema, refine, reload};

/// The keys read so far, and the scopes open around the next one.
#[derive(Debug, Default)]
pub(super) struct Collector {
    /// The path segments currently open, innermost last.
    prefix: Vec<String>,
    /// The keys collected so far, in declaration order. That is the order a hand-written table
    /// would have used, and it carries grouping that sorting destroys.
    keys: Vec<Key>,
    /// The paths already seen, so a collision is caught rather than duplicated into the output.
    seen: BTreeSet<String>,
    /// The element schema of each key that reported one, by that key's index in [`Self::keys`].
    ///
    /// Held beside the keys because an element has no path. It is composed into
    /// [`Key::constraint`] by [`Self::into_keys`], beside the constraint the key's own type
    /// justifies, so that the two cannot disagree.
    ///
    /// Each carries whether it wins over the spelling, which an element's wire form does and its
    /// shape does not, as [`Graft::wins`] explains.
    elements: BTreeMap<usize, (Map<String, Json>, bool)>,
    /// The wire form each key reported, by that key's index in [`Self::keys`], for the same reason.
    forms: BTreeMap<usize, Form>,
    /// The bounds each key reported, by that key's index in [`Self::keys`], for the same reason.
    bounds: BTreeMap<usize, Bounds>,
    /// The paths whose type refuses a key it did not declare, relative to this collector, so the
    /// described type's own level is the empty string.
    ///
    /// Read only for an element, where the shape lands in [`Key::constraint`] and no rendering
    /// option reaches it. Whether the *document* flags an undeclared key stays
    /// [`JsonSchema::closed`](super::JsonSchema::closed)'s question: a Helm chart's values carry
    /// keys belonging to the chart, and no configuration type knows about those.
    closed: BTreeSet<String>,
    /// The reload scopes currently open, which decide [`Key::reload`].
    reload: reload::Scopes,
    /// How many optional scopes are open. Inside any of them no key is
    /// [`required`](Key::required), whatever its own field says.
    optional: usize,
}

impl Collector {
    /// A collector whose keys sit below the dotted path `root`.
    pub(super) fn at(root: &str) -> Self {
        Self {
            prefix: root
                .split('.')
                .filter(|segment| !segment.is_empty())
                .map(ToOwned::to_owned)
                .collect(),
            ..Self::default()
        }
    }

    /// Reads everything `description` holds, at the current level.
    ///
    /// Recording bounds the levels [`Sink::nested`], [`Sink::flatten`] and [`Sink::repeated`] open.
    /// It does not bound [`Sink::optional`] and [`Sink::reload`], so a hand-written `Describe` that
    /// opens either without end overflows the stack there, before this runs.
    ///
    /// [`Sink::nested`]: super::Sink::nested
    /// [`Sink::flatten`]: super::Sink::flatten
    /// [`Sink::repeated`]: super::Sink::repeated
    /// [`Sink::optional`]: super::Sink::optional
    /// [`Sink::reload`]: super::Sink::reload
    ///
    /// # Panics
    /// If two fields resolve to the same key path, or `description` holds something this version
    /// cannot read. Skipping the latter would publish a schema that silently lacks keys.
    pub(super) fn read(&mut self, description: &Description) {
        for node in &description.nodes {
            match node {
                Node::Field(field) => self.field(field),
                Node::Nested(segment, inner) => {
                    self.prefix.push(segment.clone());
                    self.read(inner);
                    self.prefix.pop();
                }
                Node::Optional(inner) => {
                    self.optional += 1;
                    self.read(inner);
                    self.optional -= 1;
                }
                Node::Reload(class, inner) => {
                    self.reload.open(*class);
                    self.read(inner);
                    self.reload.close(*class);
                }
                Node::DenyUnknownFields => {
                    self.closed.insert(self.prefix.join("."));
                }
                unknown => panic!(
                    "this version of terrace-config cannot read what a configuration type \
                     reported: {unknown:?}"
                ),
            }
        }
    }

    /// The keys collected here, with everything a *type* can say about them filled in, and the
    /// levels that refuse a key they did not declare.
    ///
    /// The half of [`Schema::describe_at`](super::Schema::describe_at)'s work that needs no dialect: the two constraints
    /// and the text form, with any element schema and any reported bounds composed into the first.
    /// An element type's keys get this half and no more, because the other half derives environment
    /// spellings and an element has none to derive. That is why an element is a nested schema and
    /// not a row in the key list.
    pub(super) fn into_keys(mut self) -> (Vec<Key>, BTreeSet<String>) {
        for (index, key) in self.keys.iter_mut().enumerate() {
            let bounds = self.bounds.get(&index).copied();
            // A fixed set of values wins over a form for the reason it wins over an element: the
            // derive refuses the pair, and a hand-written `Describe` reporting both gets the set.
            let reported = self.forms.get(&index).filter(|_| key.values.is_empty());
            let (constraint, (text_form, text)) = if let Some(reported) = reported {
                (
                    Some(form::constraint(reported, bounds, &key.path)),
                    form::in_text(reported),
                )
            } else {
                let element = self.elements.get(&index).map(|(schema, wins)| Graft {
                    schema,
                    wins: *wins,
                });
                (
                    json_schema::constraint(key.ty.as_deref(), &key.values, element, bounds),
                    json_schema::text_constraint(key.ty.as_deref(), &key.values),
                )
            };
            key.constraint = constraint.map(Json::Object);
            key.text_form = text_form;
            key.text_constraint = text.map(Json::Object);
        }
        (self.keys, self.closed)
    }

    fn field(&mut self, field: &Field) {
        let mut path = self.prefix.join(".");
        if !path.is_empty() {
            path.push('.');
        }
        path.push_str(&field.name);

        assert!(
            self.seen.insert(path.clone()),
            "`{path}` is described twice. Two fields resolve to one key path, so the schema \
             cannot say which one the documentation is about."
        );

        self.keys.push(Key {
            path,
            env: None,
            env_file: None,
            secrets_file: None,
            docs: field.docs.clone(),
            // The form's name, where there is one: it is what the value *is* on the wire, and the
            // type token names a Rust type the operator never writes. Every rendering showing a
            // key's type shows this, which is the point of a form having a name.
            ty: field
                .form
                .map_or_else(|| field.ty.clone(), |form| Some(form.name.to_owned())),
            values: field.values.clone(),
            aliases: alias_paths(&self.prefix, &field.aliases),
            env_aliases: Vec::new(),
            env_file_aliases: Vec::new(),
            secrets_file_aliases: Vec::new(),
            unreachable: None,
            // Filled in by `describe_at`, beside the spellings: all three are derived from what
            // the derive collected rather than collected themselves, and doing it in one place is
            // what keeps a hand-written `Describe` from producing a key whose constraint disagrees with
            // its type.
            constraint: None,
            text_constraint: None,
            text_form: TextForm::Unknown,
            default: None,
            default_value: None,
            note: field.note.clone(),
            required: field.required && self.optional == 0,
            secret: field.secret,
            reserved: false,
            reload: self.reload.resolve(),
            stated: refine::Stated::default(),
        });

        // Beside the key rather than in it, and only when there is something to hold: an
        // unannotated key must leave `constraint` untouched, so a contract that uses neither
        // attribute carries no trace of them.
        if let Some(bounds) = field.bounds {
            self.bounds.insert(self.keys.len() - 1, bounds);
        }
        if let Some(form) = field.form {
            self.forms.insert(self.keys.len() - 1, form);
        }
        if let Some(shape) = &field.element {
            let at = &self.keys[self.keys.len() - 1].path;
            let grafted = element(shape, field.bounds, &format!("{at}.{ELEMENT}"));
            self.elements.insert(self.keys.len() - 1, grafted);
        }
    }
}

/// `shape` as a JSON Schema object, ready to be grafted into the key's constraint, and whether it
/// wins over what the spelling says at that position.
///
/// `bounds` are the key's, which land on the element: a form takes them in here, where it can be
/// held to them and named at `at`, and the walk applies them to every other shape.
fn element(shape: &Shape, bounds: Option<Bounds>, at: &str) -> (Map<String, Json>, bool) {
    match shape {
        Shape::Choice(variants) => (json_schema::choice(variants), false),
        Shape::Fields(description) => {
            let mut collector = Collector::default();
            collector.read(description);
            let (keys, closed) = collector.into_keys();
            (json_schema::element_object(&keys, &closed), false)
        }
        Shape::Form(reported) => (form::constraint(reported, bounds, at), true),
        unknown => panic!(
            "this version of terrace-config cannot read what a configuration type reported about \
             its elements: {unknown:?}"
        ),
    }
}

/// The alias names of a leaf, as full key paths under the currently open prefix.
fn alias_paths(prefix: &[String], aliases: &[String]) -> Vec<String> {
    let mut head = prefix.join(".");
    if !head.is_empty() {
        head.push('.');
    }
    aliases
        .iter()
        .map(|alias| format!("{head}{alias}"))
        .collect()
}
