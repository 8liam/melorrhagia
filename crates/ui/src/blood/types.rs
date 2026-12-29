//! What a mark is made of and where its pieces lie.

use gpui::Hsla;

use super::config::{DRIED_SATURATION, FLOW_DRIED, SHADE_LEAN};
use super::ramp;
use super::sheet::Sheet;
use crate::ThemeColors;

/// How old the blood is, from fresh to old. Each theme has its own color for
/// each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shade {
    /// Bright and wet: accent, playhead, lit steps, record, selection.
    Arterial,
    /// Deep red and wet: notes, clips, meters, most fills.
    Venous,
    /// Thin and pale: text and highlights.
    Serum,
    /// Near black and glossy: raised controls and keys.
    Clot,
    /// Brown, matt and cracked: off states, grids, borders, muted items.
    Dried,
}

impl Shade {
    /// Every shade, from fresh to old.
    pub const ALL: [Self; 5] = [
        Self::Arterial,
        Self::Venous,
        Self::Serum,
        Self::Clot,
        Self::Dried,
    ];

    /// This shade in the colors of a theme.
    pub fn ink(self, colors: &ThemeColors) -> Ink {
        match self {
            Self::Arterial => Ink::wet(colors.accent),
            Self::Venous => Ink::wet(colors.note),
            Self::Serum => Ink::wet(colors.text),
            Self::Clot => Ink::wet(colors.tool_face),
            Self::Dried => Ink::dry(colors.muted),
        }
    }
}

/// What a mark is painted with. A plain `Hsla` turns into wet blood of that
/// color. The mark is that color on the whole and thicker or thinner in
/// places, so contrast measured against the color holds for the mark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ink {
    pub(super) color: Hsla,
    pub(super) wet: bool,
}

impl Ink {
    /// Wet blood: thick and thin places and reflections of the lamp.
    pub const fn wet(color: Hsla) -> Self {
        Self { color, wet: true }
    }

    /// A dried film: matt, cracked, with a dark ring at the rim.
    pub const fn dry(color: Hsla) -> Self {
        Self { color, wet: false }
    }

    /// The same mark once it dried: browner and darker.
    pub fn dried(self) -> Self {
        Self::dry(Hsla {
            h: ramp::turn(SHADE_LEAN),
            s: (self.color.s * FLOW_DRIED.0).max(DRIED_SATURATION),
            l: self.color.l * FLOW_DRIED.1,
            a: self.color.a,
        })
    }

    /// Thinner by `opacity`.
    pub fn opacity(self, opacity: f32) -> Self {
        Self {
            color: self.color.opacity(opacity),
            ..self
        }
    }

    /// The color of the mark on the whole.
    pub const fn color(self) -> Hsla {
        self.color
    }
}

impl From<Hsla> for Ink {
    fn from(color: Hsla) -> Self {
        Self::wet(color)
    }
}

/// The way a finger went. The start is thick and the end runs dry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Flow {
    /// From left to right.
    Right,
    /// From bottom to top, as a level meter fills.
    Up,
}

/// Blood that hangs from an edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drips {
    /// How much hangs there, from 0 to 1.
    pub amount: f32,
    /// Seconds of flow, from [`super::Pulse::time`]. A fixed number gives
    /// drips that stand still.
    pub time: f32,
}

/// A place on a sheet, in picture pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Cell {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

impl Cell {
    pub(super) const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x: x as f32,
            y: y as f32,
            width: width as f32,
            height: height as f32,
        }
    }
}

/// The pieces of a smear of one thickness, in logical pixels.
pub(super) struct SmearSheet {
    pub(super) sheet: Sheet,
    pub(super) thickness: f32,
    pub(super) start: &'static [Cell],
    pub(super) short: &'static [Cell],
    pub(super) long: &'static [Cell],
    pub(super) end: &'static [Cell],
    /// Whole marks, for lengths with no room for a start and an end.
    pub(super) dab: &'static [Cell],
}

/// Splats of one size, in logical pixels.
pub(super) struct SplatSheet {
    pub(super) side: f32,
    pub(super) cells: &'static [Cell],
}

/// Drips of one width, in logical pixels. Entry `n` of each list belongs to
/// the same drip.
pub(super) struct DripSheet {
    pub(super) width: f32,
    pub(super) foot: &'static [Cell],
    pub(super) trail: &'static [Cell],
    pub(super) head: &'static [Cell],
}
