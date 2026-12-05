//! The token streams the derive emits: one `Describe` or `Values` impl per input type, and one
//! `Leaf` per field.

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::ext::IdentExt as _;
use syn::punctuated::Punctuated;
use syn::{Attribute, DeriveInput, Field, Fields, Meta, Path, Token};

use crate::attrs::{ReloadClass, attr_metas, doc_comment, path_ident, read_renames, string_value};
use crate::container::Container;
use crate::field::{ElementKind, FieldOpts};
use crate::types::{
    describes_something, element_type, is_option, not_a_container, type_text, unwrap_option,
};

/// A struct's keys.
pub(crate) fn expand_struct(
    input: &DeriveInput,
    container: &Container,
    fields: &Punctuated<Field, Token![,]>,
) -> syn::Result<TokenStream2> {
    if let Some(attribute) = &container.foreign_deserialize {
        return Err(syn::Error::new_spanned(
            &input.ident,
            format!(
                "`Describe` reports this struct's fields as the keys a configuration file holds, \
                 and `#[serde({attribute} = \"…\")]` says `Deserialize` reads another type and \
                 converts. Derive `Describe` on that type, and implement it here by hand, calling \
                 its `describe`."
            ),
        ));
    }
    if container.transparent {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`#[serde(transparent)]` reads this struct as its one field, so it has no keys for \
             `Describe` to report. Describe the value from the field that holds it, or implement \
             `Describe` by hand when what it wraps has keys.",
        ));
    }

    let krate = &container.krate;
    let mut body = TokenStream2::new();
    // First, so the level it closes is the one this type opened rather than one a field pushed.
    if container.deny_unknown_fields {
        body.extend(quote! { sink.deny_unknown_fields(); });
    }
    for field in fields {
        body.extend(field_tokens(field, container)?);
    }
    let body = within_reload(body, container.reload, krate);

    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #krate::Describe for #ident #ty_generics #where_clause {
            fn describe(sink: &mut #krate::Sink) {
                #body
            }
        }
    })
}

/// An enum's accepted values, spelled the way `serde` will accept them.
pub(crate) fn expand_enum(
    input: &DeriveInput,
    container: &Container,
    data: &syn::DataEnum,
) -> syn::Result<TokenStream2> {
    if container.reload.is_some() {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`#[config(reload = \"…\")]` describes keys, and an enum deriving `Describe` is the \
             set of values one key accepts rather than a set of keys. Put it on the field holding \
             the enum, or on the struct containing that field.",
        ));
    }

    // Before the variants are read, because with a conversion in the way they are not what a
    // configuration file may hold and there is nothing to report.
    if let Some(attribute) = &container.foreign_deserialize {
        return Err(syn::Error::new_spanned(
            &input.ident,
            format!(
                "`Describe` on an enum reports its variants as the values a key accepts, and \
                 `#[serde({attribute} = \"…\")]` says those variants are not what `Deserialize` \
                 matches — it reads something else and converts. A case-insensitive `FromStr` is \
                 the conversion that turns up, and it accepts spellings no variant is named \
                 after, so publishing the variant list would be a schema rejecting a file the \
                 loader takes. Describe such a type from the field that holds it, with \
                 `#[config(values(\"…\", \"…\"))]` naming what the conversion really accepts."
            ),
        ));
    }

    if let Some(attribute) = &container.representation {
        return Err(not_a_string(&input.ident, attribute));
    }

    let mut variants: Vec<String> = Vec::new();
    for variant in &data.variants {
        let opts = VariantOpts::parse(&variant.attrs)?;
        if opts.skip {
            continue;
        }
        if !matches!(variant.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(
                variant,
                "`Describe` on an enum reports the values a key accepts, so every variant has to \
                 *be* one value. A variant carrying data is a shape rather than a choice, and has \
                 no single spelling a configuration file could hold.",
            ));
        }

        if let Some(attribute) = &opts.not_a_string {
            return Err(not_a_string(variant, attribute));
        }
        if opts.other {
            return Err(syn::Error::new_spanned(
                variant,
                "`#[serde(other)]` reads every string no other variant names, so the accepted \
                 values are not a fixed set and listing them would be a schema rejecting a file \
                 the loader takes. `#[config(skip)]` the key that holds this type, or implement \
                 `Describe` by hand where it is held.",
            ));
        }
        let name = opts.rename.unwrap_or_else(|| {
            container
                .rename_all
                .apply_to_variant(&variant.ident.unraw().to_string())
        });
        for spelling in std::iter::once(name).chain(opts.aliases) {
            if !variants.contains(&spelling) {
                variants.push(spelling);
            }
        }
    }

    let krate = &container.krate;
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #krate::Values for #ident #ty_generics #where_clause {
            const VARIANTS: &'static [&'static str] = &[#(#variants),*];
        }
    })
}

/// The error for a variant `serde` does not read from a bare string, because of `attribute`.
fn not_a_string(spanned: impl quote::ToTokens, attribute: &str) -> syn::Error {
    syn::Error::new_spanned(
        spanned,
        format!(
            "`Describe` on an enum reports the strings a key accepts, and \
             `#[serde({attribute})]` says a variant is not read from a string. Publishing its \
             name would be a schema accepting a file the loader refuses."
        ),
    )
}

/// Options read from one enum variant's attributes.
#[derive(Default)]
pub(crate) struct VariantOpts {
    /// `#[serde(skip)]` or `#[serde(skip_deserializing)]`.
    skip: bool,
    /// `#[serde(rename = "…")]`, or its `deserialize` half.
    rename: Option<String>,
    /// Every `#[serde(alias = "…")]`: a spelling accepted beside the name.
    aliases: Vec<String>,
    /// `#[serde(untagged, with, deserialize_with)]`, whichever is written: the variant is not
    /// read from a bare string.
    not_a_string: Option<String>,
    /// `#[serde(other)]`.
    other: bool,
}

impl VariantOpts {
    pub(crate) fn parse(attrs: &[Attribute]) -> syn::Result<Self> {
        let mut opts = Self::default();
        for meta in attr_metas(attrs, "serde")? {
            match &meta {
                Meta::Path(path)
                    if path.is_ident("skip") || path.is_ident("skip_deserializing") =>
                {
                    opts.skip = true;
                }
                Meta::Path(path) if path.is_ident("untagged") => {
                    opts.not_a_string = Some(path_ident(path));
                }
                Meta::NameValue(nv)
                    if nv.path.is_ident("with") || nv.path.is_ident("deserialize_with") =>
                {
                    opts.not_a_string = Some(path_ident(&nv.path));
                }
                Meta::Path(path) if path.is_ident("other") => opts.other = true,
                Meta::NameValue(nv) if nv.path.is_ident("alias") => {
                    opts.aliases.push(string_value(&nv.value)?);
                }
                Meta::NameValue(nv) if nv.path.is_ident("rename") => {
                    opts.rename = Some(string_value(&nv.value)?);
                }
                Meta::List(list) if list.path.is_ident("rename") => {
                    read_renames(list, &mut opts.rename, &mut opts.aliases)?;
                }
                _ => {}
            }
        }
        Ok(opts)
    }
}

/// One field's contribution to the generated `describe` body.
pub(crate) fn field_tokens(field: &Field, container: &Container) -> syn::Result<TokenStream2> {
    let opts = FieldOpts::parse(field)?;
    if opts.skip {
        return Ok(TokenStream2::new());
    }
    let reload = opts.reload;
    let body = field_body(field, container, &opts)?;
    Ok(within_reload(body, reload, &container.krate))
}

/// `body`, inside a `Sink::reload` scope when a `#[config(reload = "…")]` asked for one.
pub(crate) fn within_reload(
    body: TokenStream2,
    class: Option<ReloadClass>,
    krate: &Path,
) -> TokenStream2 {
    let Some(class) = class else {
        return body;
    };
    let class = class.tokens(krate);
    quote! { sink.reload(#class, |sink| { #body }); }
}

/// Whether serde accepts a document that leaves this field out: it has a `#[serde(default)]` of
/// its own or from its container, or it is an `Option` serde reads itself: a custom deserialiser
/// turns the implicit `None` off. For a key that is what `required: false`
/// means, and for a nested section it is why none of the keys inside are required.
fn may_be_absent(opts: &FieldOpts, container: &Container, ty: &syn::Type) -> bool {
    opts.has_serde_default
        || container.field_default
        || (is_option(ty) && opts.custom_deserialize.is_none())
}

/// A field's keys, before any `#[config(reload = "…")]` scope is put around them.
pub(crate) fn field_body(
    field: &Field,
    container: &Container,
    opts: &FieldOpts,
) -> syn::Result<TokenStream2> {
    let krate = &container.krate;
    let ty = &field.ty;

    if opts.nested {
        // `Option<Inner>` recurses into `Inner`: the keys underneath exist either way, and
        // `Option` itself has no fields to describe.
        let target = unwrap_option(ty).unwrap_or(ty);
        let keys = if opts.flatten {
            // A flattened field contributes its keys at the current level, so no segment is
            // pushed. This is the one case where a field name never appears in a key path.
            quote! { sink.flatten(<#target as #krate::Describe>::describe); }
        } else {
            let name = opts.name(field, container)?;
            quote! { sink.nested(#name, <#target as #krate::Describe>::describe); }
        };
        // A section the loader can leave out requires none of its keys, whatever `Inner` says
        // about them on its own: serde fills the whole section in, or leaves it `None`. A
        // flattened one only when it is an `Option`, which serde leaves `None` when its keys are
        // missing. Any other flattened field reads its keys from the parent's map and is refused
        // when one is missing, whatever `default` it carries, so `Inner`'s own answer holds.
        let absent = if opts.flatten {
            is_option(ty)
        } else {
            may_be_absent(opts, container, ty)
        };
        return Ok(if absent {
            quote! { sink.optional(|sink| { #keys }); }
        } else {
            keys
        });
    }

    if opts.flatten {
        return Err(syn::Error::new_spanned(
            field,
            "a `#[serde(flatten)]` field must also be `#[config(nested)]`: flattening merges \
             another struct's keys into this one, so its fields are what appear in the schema. \
             Add `#[config(nested)]`, or `#[config(skip)]` to leave it undocumented.",
        ));
    }

    // After `skip`, after `nested` and after the `flatten` error, so a field that resolved its type
    // by any of those never reaches this, and the three attributes left are checked here. `range`
    // is one of them: a bound on a spelling this crate cannot read is carried alone, so an
    // annotated domain newtype publishes an interval rather than nothing.
    if opts.values.is_none()
        && opts.element.is_none()
        && opts.range.is_none()
        && opts.scalar.is_none()
    {
        describes_something(field, ty)?;
    }

    let name = opts.name(field, container)?;
    let docs = doc_comment(&field.attrs);
    let required = !may_be_absent(opts, container, ty);
    let secret = opts.secret;
    let note = opts.note.as_ref().map(|text| quote! { .note(#text) });

    // The `Option` is stripped: `required` already says whether the key may be left out, and
    // `Option<String>` in a type column says it a second time and less clearly. What an operator
    // actually has to supply is a `String`.
    let bare = unwrap_option(ty).unwrap_or(ty);
    let ty_text = type_text(bare);
    let values = opts.values.as_ref().map(|source| {
        let variants = source.tokens(bare, krate);
        quote! { .values(#variants) }
    });
    let aliases = &opts.aliases;
    let bounds = opts.range.map(|range| {
        let bounds = range.tokens(krate);
        quote! { .bounds(#bounds) }
    });
    let form = opts.scalar.as_ref().map(|source| {
        let form = source.tokens(bare, krate);
        quote! { .form(#form) }
    });

    let leaf = quote! {
        #krate::Leaf::new(#name)
            .docs(#docs)
            .ty(#ty_text)
            #values
            #bounds
            #form
            .aliases(&[#(#aliases),*])
            #note
            .required(#required)
            .secret(#secret)
    };

    // A container-typed key is still one key. What changes is that the element the type token
    // cannot name is reported alongside it, and lands nested inside the key's constraint.
    let Some(element) = &opts.element else {
        return Ok(quote! { sink.leaf(#leaf); });
    };
    // Asked for even by the literal form, which has no use for the item type: the check is that
    // the field *is* a container, and reporting an element schema at a key that holds one value
    // would say the key is an array of itself.
    let item = element_type(bare).ok_or_else(|| not_a_container(field, element.attribute()))?;
    let reported = match element {
        ElementKind::Fields => {
            quote! { #krate::Element::Fields(<#item as #krate::Describe>::describe) }
        }
        ElementKind::Choice(source) => {
            let variants = source.tokens(item, krate);
            quote! { #krate::Element::Choice(#variants) }
        }
        ElementKind::Form(source) => {
            let form = source.tokens(item, krate);
            quote! { #krate::Element::Form(#form) }
        }
    };
    Ok(quote! { sink.repeated(#leaf, #reported); })
}
