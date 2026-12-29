//! The typeface all text is set in.

mod config;
#[cfg(test)]
mod tests;

use std::borrow::Cow;

use gpui::App;

pub use config::{GUSH, HAND};

/// Makes both families available. Without them text falls back to the system
/// font, so a failure is reported and the app goes on.
pub(crate) fn register(cx: &App) {
    let files = config::FILES.map(Cow::Borrowed).to_vec();
    if let Err(error) = cx.text_system().add_fonts(files) {
        tracing::error!("the typeface did not load: {error:#}");
    }
}
