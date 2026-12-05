//! The field-level attributes: parsing `#[serde(...)]` and `#[config(...)]` on one field into the
//! options that shape its `Leaf`.

use proc_macro2::{Ident, Span, TokenStream as TokenStream2};
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{Expr, ExprLit, ExprUnary, Field, Lit, Meta, MetaList, Path, Token, Type, UnOp};

use crate::attrs::{
    ReloadClass, attr_metas, named_type, nested_metas, path_ident, read_renames, string_value,
};
use crate::container::Container;
use crate::types::type_text;

/// The spellings behind `values("trace", "debug")`, checked for the two ways such a list says
/// nothing.
///
/// Whether the list *matches the type* is not checkable here and is not checked: nothing in a
/// derive reads a foreign type's `Deserialize`. What is checkable is that the assertion is well
/// formed: an empty list claims the key accepts no value at all, and a repeated spelling is a list
/// that was edited in two places and would reach the schema's `enum` twice.
pub(crate) fn value_literals(list: &MetaList, attribute: &str) -> syn::Result<Vec<String>> {
    let mut values: Vec<String> = Vec::new();
    for expr in list.parse_args_with(Punctuated::<Expr, Token![,]>::parse_terminated)? {
        let Expr::Lit(ExprLit {
            lit: Lit::Str(literal),
            ..
        }) = &expr
        else {
            return Err(syn::Error::new_spanned(
                &expr,
                format!(
                    "`#[config({attribute}(…))]` lists the spellings a configuration file may \
                     hold, so each one is a string literal — \
                     `{attribute}(\"trace\", \"debug\")`."
                ),
            ));
        };

        let value = literal.value();
        if values.contains(&value) {
            return Err(syn::Error::new_spanned(
                literal,
                format!(
                    "`{value}` is listed twice, and a set of accepted values holds it once. A \
                     repeated spelling is a list edited in two places, and it would reach the \
                     schema's `enum` twice."
                ),
            ));
        }
        values.push(value);
    }

    if values.is_empty() {
        return Err(syn::Error::new_spanned(
            list,
            format!(
                "`#[config({attribute}())]` lists no value, so it says the key accepts nothing — \
                 a schema rejecting every configuration, including the ones that load. List the \
                 spellings, or drop the parentheses to report the type's own `Values` \
                 implementation."
            ),
        ));
    }

    Ok(values)
}

/// Options read from one field's attributes.
///
/// A bag of independent flags, which is what an attribute list is. The states are not mutually
/// exclusive and there is no order between them, so the enum this lint asks for would have to
/// enumerate the product of all of them.
#[derive(Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag per attribute; they are independent, not a state machine"
)]
pub(crate) struct FieldOpts {
    /// `#[serde(skip)]`, `#[serde(skip_deserializing)]`, or `#[config(skip)]`.
    pub(crate) skip: bool,
    /// `#[serde(flatten)]`.
    pub(crate) flatten: bool,
    /// `#[config(nested)]`.
    pub(crate) nested: bool,
    /// `#[config(secret)]`.
    pub(crate) secret: bool,
    /// `#[serde(rename = "…")]`, or its `deserialize` half.
    rename: Option<String>,
    /// `#[serde(default)]` or `#[serde(default = "…")]`.
    pub(crate) has_serde_default: bool,
    /// `#[config(note = "…")]`, the prose accompanying whatever value is observed.
    pub(crate) note: Option<String>,
    /// `#[config(values)]` or `#[config(values("…", "…"))]`: the fixed set of spellings the key
    /// accepts, and where it came from.
    pub(crate) values: Option<ValueList>,
    /// `#[config(range(...))]`: the interval the field's number has to fall in.
    pub(crate) range: Option<RangeOpts>,
    /// `#[config(scalar)]` or `#[config(scalar_from = "…")]`: the value's wire form, and where it
    /// came from.
    pub(crate) scalar: Option<ScalarSource>,
    /// `#[config(element)]` or `#[config(element_values)]`: the field is a container, and this is
    /// what one element of it holds.
    pub(crate) element: Option<ElementKind>,
    /// Every `#[serde(alias = "…")]`, which are extra spellings the key also answers to.
    pub(crate) aliases: Vec<String>,
    /// `#[serde(with = "…")]` or `#[serde(deserialize_with = "…")]`, whichever was written.
    ///
    /// Serde's two *field* attributes that replace this field's `Deserialize`, so the variants a
    /// type derives are not the spellings a file may hold. `try_from` and `from` do the same thing
    /// one level up. They are container attributes, and [`expand_enum`] refuses there.
    ///
    /// Only the name is kept. What these name is a path, and a derive cannot follow one: that a
    /// custom parse exists is the whole of what is knowable here, and it is enough to know the
    /// derived list is not it.
    pub(crate) custom_deserialize: Option<String>,
    /// `#[config(reload = "…")]`, covering this field's key or everything under it.
    pub(crate) reload: Option<ReloadClass>,
}

/// Which of the two things an element can be.
///
/// The same split as `nested` and `values` one level down, and it exists for the same reason those
/// are two attributes: a struct of named fields *has* keys, an enum of unit variants *is* a set of
/// values, and a derive looking at `Vec<Thing>` cannot tell which `Thing` is.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum ElementKind {
    /// The element derives `Describe`: it has keys of its own.
    Fields,
    /// The element is a fixed set of spellings.
    Choice(ValueList),
    /// The element has a wire form a `Scalar` publishes.
    Form(ScalarSource),
}

impl ElementKind {
    /// The attribute that asks for this, for an error message that can quote it back.
    pub(crate) fn attribute(&self) -> &'static str {
        match self {
            Self::Fields => "element",
            Self::Choice(_) => "element_values",
            Self::Form(_) => "element_scalar",
        }
    }

    /// Where a choice's spellings come from, for an error that can name both of two answers.
    ///
    /// [`ValueList::Trait`] for [`Self::Fields`] and [`Self::Form`], which have no spellings of
    /// their own. The two are only ever compared after [`Self::attribute`] has already told them
    /// apart.
    pub(crate) fn value_list(&self) -> &ValueList {
        match self {
            Self::Fields | Self::Form(_) => &ValueList::Trait,
            Self::Choice(source) => source,
        }
    }
}

/// Where a value's wire form comes from.
///
/// Two routes, mirroring the first two of [`ValueList`]: the field type's own `Scalar`
/// implementation, or another type's. There is no literal form: a form is a kind, a pattern and
/// examples, and a pattern written into an attribute on every field that uses it is a pattern
/// edited in many places, which is what the trait exists to prevent.
#[derive(Clone)]
pub(crate) enum ScalarSource {
    /// The type's own `Scalar` implementation.
    Trait,
    /// Another type's, usually a marker beside the `with` module that does the parsing.
    ///
    /// Boxed for the reason [`ValueList::From`] is.
    From(Box<Type>),
}

impl ScalarSource {
    /// The `Form` expression this reports, for a key or element whose type is `target`.
    ///
    /// A path to an associated constant, so a wrong path or a type without the implementation is a
    /// compile error at the attribute, never a key published as "any value".
    pub(crate) fn tokens(&self, target: &Type, krate: &Path) -> TokenStream2 {
        match self {
            Self::Trait => quote! { <#target as #krate::Scalar>::FORM },
            Self::From(named) => quote! { <#named as #krate::Scalar>::FORM },
        }
    }

    /// The attribute suffix that asks for this.
    pub(crate) fn spelling(&self) -> &'static str {
        match self {
            Self::Trait => "",
            Self::From(_) => "_from",
        }
    }
}

/// Compared by the text of the named type, for [`ValueList`]'s reason.
impl PartialEq for ScalarSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Trait, Self::Trait) => true,
            (Self::From(ours), Self::From(theirs)) => type_text(ours) == type_text(theirs),
            _ => false,
        }
    }
}

impl Eq for ScalarSource {}

/// Where the fixed set of spellings a key accepts comes from.
///
/// [`Self::Trait`] is the derived path and the one to prefer: the variants come from the type, so
/// they cannot drift from it. [`Self::Literal`] exists because a trait cannot always be reached:
/// `impl Values for tracing::Level` is an orphan-rule error in every crate that would want to write
/// it, and this crate will not take a dependency on `tracing` to write it here.
#[derive(Clone)]
pub(crate) enum ValueList {
    /// The type's own `Values` implementation.
    Trait,
    /// Another type's, named because the field's own has none.
    ///
    /// A `#[serde(remote = "…")]` mirror is what this exists for: serde matches the mirror's
    /// variants exactly, `Describe` on it reports those same variants under the same `rename_all`,
    /// and the two cannot drift because they are one declaration. It is still checked by the
    /// compiler, since the named type has to implement `Values`, which is what separates it from a
    /// list.
    ///
    /// Boxed because a `syn::Type` is an order of magnitude larger than either other variant, and
    /// one of these is built per annotated field.
    From(Box<Type>),
    /// Spellings the author listed, for a type no `Values` implementation can reach.
    ///
    /// Unverifiable by construction, because nothing here reads the type's `Deserialize`. That is
    /// the standing `#[config(note = "…")]` already has, and is documented as such.
    Literal(Vec<String>),
}

impl ValueList {
    /// The `&'static [&'static str]` this reports, for a key or element whose type is `target`.
    pub(crate) fn tokens(&self, target: &Type, krate: &Path) -> TokenStream2 {
        match self {
            Self::Trait => quote! { <#target as #krate::Values>::VARIANTS },
            Self::From(named) => quote! { <#named as #krate::Values>::VARIANTS },
            Self::Literal(values) => quote! { &[#(#values),*] },
        }
    }

    /// The attribute suffix that asks for this, for an error that can quote back what to write
    /// instead of what was written.
    pub(crate) fn spelling(&self) -> &'static str {
        match self {
            Self::Trait => "",
            Self::From(_) => "_from",
            Self::Literal(_) => "(…)",
        }
    }
}

/// Compared by the *text* of the named type, because `syn`'s `PartialEq` lives behind the
/// `extra-traits` feature and this crate compiles `syn` without it. The comparison exists only to
/// tell one repeated attribute from two contradicting ones.
impl PartialEq for ValueList {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Trait, Self::Trait) => true,
            (Self::From(ours), Self::From(theirs)) => type_text(ours) == type_text(theirs),
            (Self::Literal(ours), Self::Literal(theirs)) => ours == theirs,
            _ => false,
        }
    }
}

impl Eq for ValueList {}

/// A `#[config(range(...))]` bound, in the form it was written.
///
/// The literal's own kind is kept rather than everything becoming an `f64`, because an `f64` holds
/// only the integers below 2^53 exactly and a bound that arrived rounded would be a *different*
/// number than the one the field takes.
#[derive(Clone, Copy)]
pub(crate) enum BoundLit {
    Integer(i64),
    Fractional(f64),
}

impl BoundLit {
    /// The expression reconstructing this as a `Bound`.
    pub(crate) fn tokens(self, krate: &Path) -> TokenStream2 {
        match self {
            Self::Integer(value) => quote! { #krate::Bound::Integer(#value) },
            Self::Fractional(value) => quote! { #krate::Bound::Fractional(#value) },
        }
    }

    /// Whether this is the greater number, compared exactly: an `f64` cannot tell neighbouring
    /// integers above 2^53 apart.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the float is whole, and one outside `i128` saturates past every `i64`"
    )]
    pub(crate) fn is_above(self, other: Self) -> bool {
        match (self, other) {
            (Self::Integer(ours), Self::Integer(theirs)) => ours > theirs,
            (Self::Fractional(ours), Self::Fractional(theirs)) => ours > theirs,
            // An integer is above a number exactly when it is above that number's floor.
            (Self::Integer(ours), Self::Fractional(theirs)) => {
                i128::from(ours) > theirs.floor() as i128
            }
            (Self::Fractional(ours), Self::Integer(theirs)) => {
                ours.ceil() as i128 > i128::from(theirs)
            }
        }
    }
}

/// Which end of a range a bound names.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edge {
    Lower,
    Upper,
}

impl Edge {
    /// The two spellings that set this end, for an error that can name both.
    pub(crate) fn spellings(self) -> &'static str {
        match self {
            Self::Lower => "`min` and `exclusive_min`",
            Self::Upper => "`max` and `exclusive_max`",
        }
    }
}

/// The bounds one field's `#[config(range(...))]` asks for.
#[derive(Default, Clone, Copy)]
pub(crate) struct RangeOpts {
    min: Option<BoundLit>,
    max: Option<BoundLit>,
    min_exclusive: bool,
    max_exclusive: bool,
}

impl RangeOpts {
    /// Reads one `range(...)` list into this, rejecting an end that is already set.
    ///
    /// Additive across attributes, so `#[config(range(min = 0), range(max = 1))]` means what it
    /// looks like. Each end is settable once, though, because `min = 0, exclusive_min = 1` is two
    /// answers to one question and picking either would be the silent wrong answer this derive
    /// refuses everywhere else.
    ///
    /// On a `skipped` field, which emits no bounds, setting an end twice does no harm.
    pub(crate) fn extend(&mut self, list: &MetaList, skipped: bool) -> syn::Result<()> {
        let bounds = nested_metas(list)?;
        if bounds.is_empty() {
            return Err(syn::Error::new_spanned(
                list,
                "`#[config(range(...))]` with no bounds says nothing about the value. It takes \
                 `min`, `max`, `exclusive_min` and `exclusive_max`, at least one of them.",
            ));
        }

        for meta in bounds {
            let Meta::NameValue(nv) = &meta else {
                return Err(syn::Error::new_spanned(
                    &meta,
                    "a range bound is written `name = number`, as in `min = 0` or `max = 1.0`.",
                ));
            };

            let (edge, exclusive) = if nv.path.is_ident("min") {
                (Edge::Lower, false)
            } else if nv.path.is_ident("exclusive_min") {
                (Edge::Lower, true)
            } else if nv.path.is_ident("max") {
                (Edge::Upper, false)
            } else if nv.path.is_ident("exclusive_max") {
                (Edge::Upper, true)
            } else {
                return Err(syn::Error::new_spanned(
                    &nv.path,
                    "unknown `#[config(range(...))]` bound. The four are `min`, `max`, \
                     `exclusive_min` and `exclusive_max`.",
                ));
            };

            let bound = bound_literal(&nv.value)?;
            let held = match edge {
                Edge::Lower => &mut self.min,
                Edge::Upper => &mut self.max,
            };
            if held.is_some() && !skipped {
                return Err(syn::Error::new_spanned(
                    nv,
                    format!(
                        "{} are the same end of the range, and this field sets it twice.",
                        edge.spellings()
                    ),
                ));
            }
            *held = Some(bound);
            match edge {
                Edge::Lower => self.min_exclusive = exclusive,
                Edge::Upper => self.max_exclusive = exclusive,
            }
        }

        Ok(())
    }

    /// The two attribute names that set these ends, so an error can quote back what was written
    /// rather than a canonical spelling the field does not use.
    pub(crate) fn as_written(self) -> (&'static str, &'static str) {
        (
            if self.min_exclusive {
                "exclusive_min"
            } else {
                "min"
            },
            if self.max_exclusive {
                "exclusive_max"
            } else {
                "max"
            },
        )
    }

    /// The expression building the `Bounds` these produce.
    pub(crate) fn tokens(self, krate: &Path) -> TokenStream2 {
        let (min, max) = self.as_written();
        let end = |method: &str, bound: BoundLit| {
            let method = Ident::new(method, Span::call_site());
            let bound = bound.tokens(krate);
            quote! { .#method(#bound) }
        };
        let min = self.min.map(|bound| end(min, bound));
        let max = self.max.map(|bound| end(max, bound));
        quote! { #krate::Bounds::new() #min #max }
    }
}

/// The number behind `name = 0` or `name = -1.5`.
///
/// A negation is a unary expression rather than part of the literal, so it is unwrapped here. An
/// attribute holding `min = -1` parses as `Expr::Unary` and would otherwise be rejected as "not a
/// literal", which names the wrong problem.
pub(crate) fn bound_literal(expr: &Expr) -> syn::Result<BoundLit> {
    let (negated, expr) = match expr {
        Expr::Unary(ExprUnary {
            op: UnOp::Neg(_),
            expr,
            ..
        }) => (true, &**expr),
        other => (false, other),
    };

    let Expr::Lit(ExprLit { lit, .. }) = expr else {
        return Err(syn::Error::new_spanned(
            expr,
            "a range bound is a numeric literal, as in `min = 0` or `max = 1.0`.",
        ));
    };

    match lit {
        Lit::Int(int) => {
            // With its sign, because `i64::MIN` has no positive counterpart to negate.
            let sign = if negated { "-" } else { "" };
            format!("{sign}{}", int.base10_digits())
                .parse()
                .map(BoundLit::Integer)
                .map_err(|error| syn::Error::new_spanned(int, error))
        }
        Lit::Float(float) => {
            let value: f64 = float.base10_parse()?;
            if !value.is_finite() {
                return Err(syn::Error::new_spanned(
                    float,
                    "a range bound has to be a finite number. JSON has no spelling for an \
                     infinity, so a schema could not carry this one.",
                ));
            }
            Ok(BoundLit::Fractional(if negated { -value } else { value }))
        }
        other => Err(syn::Error::new_spanned(
            other,
            "a range bound is a numeric literal, as in `min = 0` or `max = 1.0`.",
        )),
    }
}

impl FieldOpts {
    pub(crate) fn parse(field: &Field) -> syn::Result<Self> {
        let mut opts = Self::default();

        for meta in attr_metas(&field.attrs, "serde")? {
            match &meta {
                Meta::Path(path) => {
                    if path.is_ident("skip") || path.is_ident("skip_deserializing") {
                        opts.skip = true;
                    } else if path.is_ident("flatten") {
                        opts.flatten = true;
                    } else if path.is_ident("default") {
                        opts.has_serde_default = true;
                    }
                }
                Meta::NameValue(nv) if nv.path.is_ident("default") => opts.has_serde_default = true,
                // An alias is a second name the key answers to. Left out of the schema it is a
                // spelling that works and is documented nowhere: the same class of silent gap as a
                // wrong environment variable, pointing the other way.
                Meta::NameValue(nv) if nv.path.is_ident("alias") => {
                    opts.aliases.push(string_value(&nv.value)?);
                }
                Meta::NameValue(nv) if nv.path.is_ident("rename") => {
                    opts.rename = Some(string_value(&nv.value)?);
                }
                Meta::NameValue(nv)
                    if nv.path.is_ident("with") || nv.path.is_ident("deserialize_with") =>
                {
                    opts.custom_deserialize = Some(path_ident(&nv.path));
                }
                Meta::List(list) if list.path.is_ident("rename") => {
                    read_renames(list, &mut opts.rename, &mut opts.aliases)?;
                }
                _ => {}
            }
        }

        let config = attr_metas(&field.attrs, "config")?;
        // Before the rest is read, because it decides whether a contradiction there matters.
        opts.skip |=
            (config.iter()).any(|meta| matches!(meta, Meta::Path(path) if path.is_ident("skip")));
        for meta in config {
            if opts.read_scalar(&meta, field)? {
                continue;
            }
            match &meta {
                Meta::Path(path) if path.is_ident("nested") => opts.nested = true,
                Meta::Path(path) if path.is_ident("secret") => opts.secret = true,
                Meta::Path(path) if path.is_ident("skip") => {}
                Meta::Path(path) if path.is_ident("values") => {
                    opts.set_values(ValueList::Trait, field)?;
                }
                Meta::Path(path) if path.is_ident("element") => {
                    opts.set_element(ElementKind::Fields, field)?;
                }
                Meta::Path(path) if path.is_ident("element_values") => {
                    opts.set_element(ElementKind::Choice(ValueList::Trait), field)?;
                }
                Meta::NameValue(nv) if nv.path.is_ident("note") => {
                    opts.note = Some(string_value(&nv.value)?);
                }
                Meta::NameValue(nv) if nv.path.is_ident("reload") => {
                    opts.reload = Some(ReloadClass::parse(&nv.value)?);
                }
                Meta::NameValue(nv) if nv.path.is_ident("values_from") => {
                    let named = named_type(&nv.value, "values_from")?;
                    opts.set_values(ValueList::From(Box::new(named)), field)?;
                }
                Meta::NameValue(nv) if nv.path.is_ident("element_values_from") => {
                    let named = named_type(&nv.value, "element_values_from")?;
                    opts.set_element(ElementKind::Choice(ValueList::From(Box::new(named))), field)?;
                }
                Meta::List(list) if list.path.is_ident("range") => {
                    opts.range.get_or_insert_default().extend(list, opts.skip)?;
                }
                // The literal forms. `range` is the precedent: an option that takes arguments is
                // a `Meta::List`, and the bare `Meta::Path` spelling keeps the meaning it had.
                Meta::List(list) if list.path.is_ident("values") => {
                    let values = value_literals(list, "values")?;
                    opts.set_values(ValueList::Literal(values), field)?;
                }
                Meta::List(list) if list.path.is_ident("element_values") => {
                    let values = value_literals(list, "element_values")?;
                    opts.set_element(ElementKind::Choice(ValueList::Literal(values)), field)?;
                }
                // `default` is the spelling a reader reaches for when they mean `note`, but `note`
                // accompanies the observed value and never replaces it. Named rather than left to
                // the catch-all, because the fix is a rename plus a reworded string, and a bare
                // "unknown option" would not say that.
                Meta::NameValue(nv) if nv.path.is_ident("default") => {
                    return Err(syn::Error::new_spanned(
                        nv,
                        "`#[config(default = \"…\")]` is now `#[config(note = \"…\")]`, and the \
                         prose no longer replaces the observed default — both are reported, so a \
                         note reading \"0 (permanent)\" should become just \"permanent\".",
                    ));
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        other,
                        "unknown `#[config(...)]` option. The field options are `nested`, \
                         `secret`, `skip`, `values`, `values(…)`, `values_from = \"…\"`, \
                         `scalar`, `scalar_from = \"…\"`, `element`, `element_values`, \
                         `element_values(…)`, `element_values_from = \"…\"`, \
                         `element_scalar`, `element_scalar_from = \"…\"`, `note = \"…\"`, \
                         `reload = \"…\"`, and `range(…)`.",
                    ));
                }
            }
        }

        // A skipped field emits nothing, so a combination that cannot mean anything does no harm,
        // and `skip` is the fix several of these errors offer.
        if !opts.skip {
            opts.check(field)?;
        }
        Ok(opts)
    }

    /// The combinations that cannot mean anything, rejected with the fix rather than resolved by
    /// picking one.
    ///
    /// Separate from [`Self::parse`] because it is a separate job: reading an attribute list is
    /// about what serde and this derive spell, and this is about which of those claims can hold at
    /// once.
    pub(crate) fn check(&self, field: &Field) -> syn::Result<()> {
        if self.nested
            && (self.secret
                || self.note.is_some()
                || self.values.is_some()
                || self.range.is_some()
                || self.scalar.is_some())
        {
            return Err(syn::Error::new_spanned(
                field,
                "`#[config(nested)]` describes a subtree, which has no single value to mark \
                 secret, to annotate, to enumerate, to bound, or to give a wire form. Put \
                 `secret`, `note`, `values`, `range` or `scalar` on the leaf fields inside it.",
            ));
        }

        self.check_scalar(field)?;

        // A bound on an element with a wire form is a bound on that form, which is what `range`
        // means for a number, so `element_scalar` is the one element attribute it combines with.
        if let Some(element) = &self.element
            && !matches!(element, ElementKind::Form(_))
            && self.range.is_some()
        {
            let attribute = element.attribute();
            return Err(syn::Error::new_spanned(
                field,
                format!(
                    "`#[config({attribute})]` and `#[config(range(...))]` describe the same \
                     position — what one element of the container holds. `{attribute}` says it \
                     is a type with a shape of its own, `range` says it is a number in an \
                     interval, and an element is one or the other. A bound on a field *inside* a \
                     described element belongs on that element type's own field."
                ),
            ));
        }

        if let Some(range) = self.range
            && let (Some(min), Some(max)) = (range.min, range.max)
            && min.is_above(max)
        {
            let (lower, upper) = range.as_written();
            return Err(syn::Error::new_spanned(
                field,
                format!(
                    "`{lower}` is above `{upper}`, so this range accepts no value at all. A \
                     schema saying that rejects every configuration, including the ones that load."
                ),
            ));
        }

        // The trap `docs/SCHEMA.md` has described in prose since the feature shipped, checked:
        // a derived variant list is `serde`'s derived wire form, and each of these four says the
        // wire form is something else. A named type and a literal list are both the author saying
        // what the conversion accepts, so neither is refused.
        if let Some(written) = &self.custom_deserialize {
            let derived = match (&self.values, &self.element) {
                (Some(ValueList::Trait), _) => Some("values"),
                (_, Some(ElementKind::Choice(ValueList::Trait))) => Some("element_values"),
                _ => None,
            };
            if let Some(asked) = derived {
                return Err(syn::Error::new_spanned(
                    field,
                    format!(
                        "`#[config({asked})]` reports the variants `Describe` derives, which are \
                         `serde`'s derived wire form — and `#[serde({written} = \"…\")]` on this \
                         field says the wire form is something else. A case-insensitive `FromStr` \
                         is the conversion that turns up, and it accepts spellings no variant is \
                         named after, so the derived list would reject a file the loader takes. \
                         Name the type that does describe the accepted set with \
                         `#[config({asked}_from = \"…\")]`, list the spellings with \
                         `#[config({asked}(\"…\", \"…\"))]`, or `#[config(skip)]` the key."
                    ),
                ));
            }
        }

        if self.element.is_some() && (self.nested || self.values.is_some()) {
            return Err(syn::Error::new_spanned(
                field,
                "`#[config(nested)]` and `#[config(values)]` describe the field's own type, and \
                 `#[config(element)]` describes what a container of that type holds — so a field \
                 carrying both says its value is two different things. A container's keys are its \
                 elements' keys and belong in the element schema; drop `nested` or `values`.",
            ));
        }

        Ok(())
    }

    /// The combinations with a wire form that cannot mean anything. Part of [`Self::check`].
    fn check_scalar(&self, field: &Field) -> syn::Result<()> {
        if let Some(scalar) = &self.scalar
            && self.values.is_some()
        {
            return Err(syn::Error::new_spanned(
                field,
                format!(
                    "`#[config(scalar{})]` says what the key's value looks like on the wire, and \
                     `#[config(values)]` says it is one of a fixed set of spellings. A key is one \
                     or the other: drop `scalar` if the set is the whole answer, or `values` if \
                     the form is.",
                    scalar.spelling()
                ),
            ));
        }

        if let Some(scalar) = &self.scalar
            && let Some(element) = &self.element
        {
            let attribute = element.attribute();
            return Err(syn::Error::new_spanned(
                field,
                format!(
                    "`#[config(scalar{})]` gives the whole value one wire form, and \
                     `#[config({attribute})]` says it is a container whose elements have a shape \
                     of their own. A value is one or the other: use `element_scalar` if it is \
                     the elements that have the form.",
                    scalar.spelling()
                ),
            ));
        }

        if self.range.is_some() && self.values.is_some() {
            return Err(syn::Error::new_spanned(
                field,
                "`#[config(values)]` says the key holds one of a fixed set of spellings, and \
                 `#[config(range(...))]` says it holds a number in an interval. A key is one or \
                 the other, and a field claiming both leaves the derive to pick.",
            ));
        }

        Ok(())
    }

    /// Reads one of the four wire-form attributes, and says whether `meta` was one.
    fn read_scalar(&mut self, meta: &Meta, field: &Field) -> syn::Result<bool> {
        match meta {
            Meta::Path(path) if path.is_ident("scalar") => {
                self.set_scalar(ScalarSource::Trait, field)?;
            }
            Meta::Path(path) if path.is_ident("element_scalar") => {
                self.set_element(ElementKind::Form(ScalarSource::Trait), field)?;
            }
            Meta::NameValue(nv) if nv.path.is_ident("scalar_from") => {
                let named = named_type(&nv.value, "scalar_from")?;
                self.set_scalar(ScalarSource::From(Box::new(named)), field)?;
            }
            Meta::NameValue(nv) if nv.path.is_ident("element_scalar_from") => {
                let named = named_type(&nv.value, "element_scalar_from")?;
                self.set_element(
                    ElementKind::Form(ScalarSource::From(Box::new(named))),
                    field,
                )?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Records what shape one element of this field's container has.
    ///
    /// Repeating the same attribute is harmless. Asking for both is not. An element is a type with
    /// keys of its own or an enum of unit variants, never both, and a field claiming both leaves
    /// the derive to pick, which is the silent wrong answer this crate refuses everywhere else.
    pub(crate) fn set_element(&mut self, kind: ElementKind, field: &Field) -> syn::Result<()> {
        match &self.element {
            _ if self.skip => Ok(()),
            Some(held) if held.attribute() != kind.attribute() => Err(syn::Error::new_spanned(
                field,
                format!(
                    "`#[config({})]` and `#[config({})]` describe the same element two ways. It \
                     is a type with keys of its own, which `element` reports, an enum of unit \
                     variants, which `element_values` reports, or a value with a wire form, \
                     which `element_scalar` reports — one of them.",
                    held.attribute(),
                    kind.attribute()
                ),
            )),
            Some(held) if *held != kind => {
                let message = match (held, &kind) {
                    (ElementKind::Form(ours), ElementKind::Form(theirs)) => format!(
                        "`element_scalar{}` and `element_scalar{}` name one element's wire form \
                         two different ways, and an element has one. Bare, it is the element \
                         type's own `Scalar` implementation; `_from` is another type's.",
                        ours.spelling(),
                        theirs.spelling()
                    ),
                    _ => format!(
                        "`element_values{}` and `element_values{}` name the spellings one element \
                         accepts two different ways, and an element accepts one set. Bare, it is \
                         the element type's own `Values` implementation; `_from` is another \
                         type's; a list is the list.",
                        held.value_list().spelling(),
                        kind.value_list().spelling()
                    ),
                };
                Err(syn::Error::new_spanned(field, message))
            }
            _ => {
                self.element = Some(kind);
                Ok(())
            }
        }
    }

    /// Records where this key's wire form comes from.
    ///
    /// Repeating the attribute is harmless; naming two sources is not, for the reason
    /// [`Self::set_values`] gives.
    pub(crate) fn set_scalar(&mut self, source: ScalarSource, field: &Field) -> syn::Result<()> {
        if !self.skip
            && let Some(held) = &self.scalar
            && *held != source
        {
            return Err(syn::Error::new_spanned(
                field,
                format!(
                    "`scalar{}` and `scalar{}` name this key's wire form two different ways, and \
                     a key has one. Bare, it is the field type's own `Scalar` implementation; \
                     `_from` is another type's.",
                    held.spelling(),
                    source.spelling()
                ),
            ));
        }
        self.scalar = Some(source);
        Ok(())
    }

    /// Records where the values this key accepts come from.
    ///
    /// Repeating the attribute says nothing new, which is not the same as saying two things: bare
    /// `values` reports the field type's own `Values` implementation and a list reports the list,
    /// and a field asking for both leaves the derive to pick.
    pub(crate) fn set_values(&mut self, source: ValueList, field: &Field) -> syn::Result<()> {
        if !self.skip
            && let Some(held) = &self.values
            && *held != source
        {
            return Err(syn::Error::new_spanned(
                field,
                format!(
                    "`values{}` and `values{}` name the values this key accepts two different \
                     ways, and a key accepts one set. Bare, it is the field type's own `Values` \
                     implementation; `_from` is another type's; a list is the list.",
                    held.spelling(),
                    source.spelling()
                ),
            ));
        }
        self.values = Some(source);
        Ok(())
    }

    /// The key segment this field contributes, which must be the one serde will look for.
    pub(crate) fn name(&self, field: &Field, container: &Container) -> syn::Result<String> {
        if let Some(rename) = &self.rename {
            return Ok(rename.clone());
        }
        let ident = field
            .ident
            .as_ref()
            .ok_or_else(|| syn::Error::new_spanned(field, "expected a named field"))?;
        // `r#type` is spelled `type` in every serialisation format.
        let raw = ident.to_string();
        let name = raw.strip_prefix("r#").unwrap_or(&raw);
        Ok(container.rename_all.apply(name))
    }
}
