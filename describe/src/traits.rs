//! What a type implements to be described.

use crate::Sink;

/// A type whose configuration keys can be enumerated.
///
/// Derived with [`#[derive(Describe)]`](macro@crate::Describe). Implementing it by hand is supported and
/// occasionally necessary, for a newtype over a `HashMap` whose keys the derive cannot see.
pub trait Describe {
    /// Pushes this type's keys into `sink`, relative to whatever prefix `sink` already holds.
    fn describe(sink: &mut Sink);
}

/// A type whose accepted values are a fixed set: an enum of unit variants.
///
/// Derived by [`#[derive(Describe)]`](macro@crate::Describe) on an enum, and pulled into a key by
/// `#[config(values)]` on the field. The variants are spelled the way `serde` will accept them,
/// `#[serde(rename_all)]` and all, because a table that printed `Info` where the file must say
/// `info` documents a value nobody can set.
///
/// A trait, so a foreign enum is out of reach: the orphan rule sits between an application and
/// `impl Values for other::Compression`. Two field attributes reach past it.
/// `#[config(values_from = "…")]` names a local type that *does* implement this, usually a
/// `#[serde(remote = "…")]` mirror. `#[config(values("…", "…"))]` lists the spellings outright when
/// no mirror can be written. Both report through this same field, so no rendering can tell the
/// three routes apart.
pub trait Values {
    /// Every value the type accepts, in declaration order, each variant's aliases after its name.
    const VARIANTS: &'static [&'static str];
}
