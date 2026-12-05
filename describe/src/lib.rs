//! The interface a library describes its configuration through.
//!
//! `terrace-config` reads a description and turns it into a reference table, a JSON Schema and a
//! contract. A library that only *publishes* one (its configuration struct and the rules it checks)
//! depends on this crate alone, so its types do not change identity whenever the loader is released.
//!
//! [`Sink`] records what it is told into a [`Description`] and interprets none of it. Everything
//! that decides what a description *means* lives in `terrace-config`. Keep it that way: logic here
//! would need a release here, and a release here is the thing every consumer has to move together.
//!
//! # Stability
//!
//! Cargo does not unify git dependencies on different tags, so every crate in a build has to name
//! the **same** `terrace-describe-vX.Y.Z` tag, patch releases included. Release rarely.
//!
//! Every public type that can grow is `#[non_exhaustive]`, and [`Leaf`], [`Bounds`] and [`Form`] are
//! built with methods, so that a new attribute is an addition and not a breaking change.

mod condition;
mod form;
mod leaf;
mod record;
mod refine;
mod reload;
mod sink;
mod traits;

pub use condition::Condition;
pub use form::{Form, FormKind, Scalar};
pub use leaf::{Bound, Bounds, Leaf};
pub use record::{Description, Field, Node, Shape};
pub use refine::{ELEMENT, Refine, Refinement};
pub use reload::Reload;
pub use sink::{Element, MAX_DEPTH, Sink};
pub use terrace_describe_macros::Describe;
pub use traits::{Describe, Values};

/// [`Describe`](trait@Describe) as `terrace-config` re-exports it: the same trait, beside a derive
/// whose output names `::terrace_config::schema`.
///
/// A module, because one path cannot import the trait without the derive of the same name.
#[doc(hidden)]
pub mod config {
    pub use crate::traits::Describe;
    pub use terrace_describe_macros::DescribeThroughConfig as Describe;
}
