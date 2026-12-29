//! Melorrhagia's own glyph set for FL-style toolbars and panel chrome.

mod brush;
mod component;
mod config;
mod glyphs;
mod paint;
mod types;

#[cfg(test)]
mod tests;

pub use paint::{CHANNEL_ICON_CHOICES, paint_sprite};
pub use types::*;
