//! Configuration scalars shared by libraries that describe their configuration for
//! `terrace-config`.
//!
//! A scalar is a value configuration writes as one string, such as `15m` or
//! `https://app.example.com`. Each library used to carry its own parser and its own
//! [`Scalar`](terrace_describe::Scalar) form for these; this crate holds one of each, so every
//! library reads `1h 30m` the same way and publishes the same form for it.
//!
//! - [`duration`]: [`duration::parse`] and [`duration::format`], `serde` adapters for
//!   [`std::time::Duration`] (feature `serde`, on by default) and `time::Duration` (feature
//!   `time`), and the [`DurationText`] form.
//! - [`UrlText`]: the form of a URL field whose type parses it (such as `url::Url`).
//!
//! Use a form with `#[config(scalar_from = "terrace_scalars::DurationText")]` on the field.
//!
//! ```
//! # #[cfg(feature = "serde")] {
//! use std::time::Duration;
//!
//! #[derive(serde::Deserialize, terrace_describe::Describe)]
//! struct Settings {
//!     /// How long an idle connection stays open.
//!     #[serde(with = "terrace_scalars::duration")]
//!     #[config(scalar_from = "terrace_scalars::DurationText")]
//!     idle: Duration,
//! }
//!
//! let settings: Settings = serde_json::from_str(r#"{"idle": "1h 30m"}"#).unwrap();
//! assert_eq!(settings.idle, Duration::from_mins(90));
//! # }
//! ```
//!
//! # Stability
//!
//! The forms are part of the published schema of every library that uses them, so a change to a
//! pattern or an example is a change to those schemas. This crate depends on the same
//! `terrace-describe` tag its consumers must name.

pub mod duration;
mod url;

pub use duration::DurationText;
pub use url::UrlText;
