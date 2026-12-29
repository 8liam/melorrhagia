//! App window and logging constants.

/// Window title.
pub(crate) const APP_TITLE: &str = "Melorrhagia";
/// Window id on Linux. Matches `packaging/linux/melorrhagia.desktop`.
#[cfg(target_os = "linux")]
pub(crate) const APP_ID: &str = "melorrhagia";
/// Used when `RUST_LOG` is not set.
pub(crate) const DEFAULT_LOG_FILTER: &str = "info";
/// Initial window width in pixels.
pub(crate) const WINDOW_WIDTH: f32 = 1440.0;
/// Initial window content height in pixels.
pub(crate) const WINDOW_HEIGHT: f32 = 900.0;
