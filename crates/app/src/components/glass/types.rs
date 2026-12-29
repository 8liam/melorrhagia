use std::time::Instant;

use gpui::Subscription;

/// A layer over the whole window that takes no input.
pub(crate) struct Glass {
    /// When the bleed clock was last fed.
    pub(super) fed: Instant,
    pub(super) _engine: Subscription,
}
