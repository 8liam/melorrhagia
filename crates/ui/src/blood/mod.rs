//! Marks made with blood. Everything the app draws is one of them.
//!
//! Paint functions work from inside a canvas. [`BloodExt`] puts the same marks
//! behind the content of a `div`. Shapes come from a [`Seed`], so a mark keeps
//! its shape between frames. `docs/blood.md` says which mark to use for what.

mod bake;
mod clock;
mod config;
mod element;
mod fills;
mod marks;
mod ramp;
mod ribbon;
mod seed;
mod sheet;
mod smear;
#[cfg(test)]
mod tests;
mod types;

pub use clock::{BleedingStatus, Pulse, Vitals, bleeding, feed, pulse, set_bleeding, spatter};
pub use config::{BLOOD_SWATCHES, CLIPPING_LEVEL};
pub use element::{BloodExt, blood_canvas};
pub use fills::{backdrop, dried_fill, pool, wet_fill};
pub use marks::{drips, frame, splat, stroke};
pub use ribbon::{arc, curve, polyline, ring};
pub use seed::Seed;
pub use smear::smear;
pub use types::{Drips, Flow, Ink, Shade};
