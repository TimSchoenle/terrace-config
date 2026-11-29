//! Whether a rebuild applies a change to a key.

use serde::{Deserialize, Serialize};

/// Whether a rebuild applies a change to one key.
///
/// Published on terrace-config's `Key::reload`. Absent means undeclared, which a consumer
/// reads as [`Self::Restart`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Reload {
    /// The value is consumed inside the runtime a rebuild reconstructs, so a rebuild applies it.
    Live,
    /// The value is applied only at process start.
    ///
    /// Either it is consumed before the supervisor runs, or changing it under live traffic is
    /// unsafe and the author wants a rollout's readiness gating and rollback instead. A rebuild
    /// keeps it at its boot value, through terrace-config's `Terrace::reloader`.
    Restart,
    /// A class a later version of this crate names and this one does not.
    ///
    /// Read as [`Self::Restart`], the degradation target `FORMAT.md` sets. Kept distinct rather
    /// than folded in, so a reader can say it degraded instead of claiming the document said
    /// `restart`.
    #[serde(other)]
    Other,
}

impl Reload {
    /// Whether a rebuild applies a change to the key, which is `true` for [`Self::Live`] only.
    #[must_use]
    pub const fn is_live(self) -> bool {
        matches!(self, Self::Live)
    }

    /// The spelling the contract publishes.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Restart => "restart",
            Self::Other => "other",
        }
    }
}
