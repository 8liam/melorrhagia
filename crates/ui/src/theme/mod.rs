//! Color and size tokens.

mod age;
mod component;
mod config;
mod contrast;
#[cfg(test)]
mod tests;
#[allow(clippy::module_inception)]
mod theme;
mod types;

#[cfg(test)]
pub(crate) use contrast::contrast;

pub use age::aged;
pub use config::{CONTROL_CORNER, SURFACE_CORNER};
pub use theme::{follow_appearance, init, set_theme, theme, theme_status};
pub use types::*;
