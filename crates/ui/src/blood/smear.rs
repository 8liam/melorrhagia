//! A finger dragged through blood: a thick start, grooves, and an end that
//! runs dry.

use gpui::{Bounds, Pixels, Window, fill, point, px, size};

use super::bake::Brush;
use super::config::{DAB_RATIO, MIN_LENGTH, MIN_THICKNESS};
use super::seed::Seed;
use super::sheet::{ACROSS, UPRIGHT};
use super::types::{Cell, Flow, Ink, SmearSheet};

/// Rolls of a smear's seed. Pieces along it use the ones from `PIECES` on.
const START: u64 = 0;
const END: u64 = 1;
const DAB: u64 = 2;
const PIECES: u64 = 8;
/// Dabs this close to the best fit, as a ratio, are as good.
const DAB_SLACK: f32 = 1.12;

/// Fills `bounds` with one smear: notes, clips, meters, faders, selected rows.
/// Any length works. The end runs dry inside the last two thicknesses, so
/// text belongs before it; [`super::pool`] is full to every edge.
///
/// Under 3 px either way it is a plain rectangle.
pub fn smear(
    bounds: Bounds<Pixels>,
    flow: Flow,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let ink = ink.into();
    let (length, thickness) = flow.measure(bounds);
    if length <= 0.0 || thickness <= 0.0 {
        return;
    }
    if thickness < MIN_THICKNESS || length < MIN_LENGTH {
        window.paint_quad(fill(bounds, ink.color));
        return;
    }
    drag(bounds, flow, ink, seed, window);
}

impl Flow {
    /// Length and thickness of a smear over `bounds`.
    fn measure(self, bounds: Bounds<Pixels>) -> (f32, f32) {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        match self {
            Self::Right => (width, height),
            Self::Up => (height, width),
        }
    }

    /// The part of `bounds` from `from` over `length`, counted from the start.
    fn part(self, bounds: Bounds<Pixels>, from: f32, length: f32) -> Bounds<Pixels> {
        match self {
            Self::Right => Bounds::new(
                point(bounds.left() + px(from), bounds.top()),
                size(px(length), bounds.size.height),
            ),
            Self::Up => Bounds::new(
                point(bounds.left(), bounds.bottom() - px(from + length)),
                size(bounds.size.width, px(length)),
            ),
        }
    }

    /// Length of a piece in thicknesses.
    fn share(self, cell: &Cell) -> f32 {
        match self {
            Self::Right => cell.width / cell.height,
            Self::Up => cell.height / cell.width,
        }
    }
}

/// The sheet drawn closest to `thickness`.
fn sheet(flow: Flow, thickness: f32) -> Option<&'static SmearSheet> {
    let sheets = match flow {
        Flow::Right => ACROSS,
        Flow::Up => UPRIGHT,
    };
    let off = |sheet: &SmearSheet| (sheet.thickness / thickness).ln().abs();
    sheets.iter().min_by(|a, b| off(a).total_cmp(&off(b)))
}

/// A smear of any size, without the plain fallback.
pub(super) fn drag(bounds: Bounds<Pixels>, flow: Flow, ink: Ink, seed: Seed, window: &mut Window) {
    let (length, thickness) = flow.measure(bounds);
    let Some(sheet) = sheet(flow, thickness) else {
        return;
    };
    let Some(brush) = Brush::new(sheet.sheet, ink, window) else {
        return;
    };
    if !brush.shows(&bounds) {
        return;
    }
    let ratio = length / thickness;
    if ratio < DAB_RATIO {
        if let Some(cell) = dab(sheet, flow, ratio, seed) {
            brush.paint(cell, bounds, window);
        }
        return;
    }
    let mut from = 0.0;
    lay(sheet, flow, ratio, seed, |cell, share| {
        let long = share * thickness;
        brush.paint(cell, flow.part(bounds, from, long), window);
        from += long;
    });
}

/// The touch that needs the least stretching. Seeds choose between equals.
fn dab(sheet: &SmearSheet, flow: Flow, ratio: f32, seed: Seed) -> Option<&'static Cell> {
    let off = |cell: &Cell| {
        let stretch = flow.share(cell) / ratio;
        stretch.max(1.0 / stretch)
    };
    let best = sheet.dab.iter().map(off).fold(f32::INFINITY, f32::min);
    let fits = |cell: &&'static Cell| off(cell) <= best * DAB_SLACK;
    let count = sheet.dab.iter().filter(fits).count();
    let index = (seed.roll(DAB) * count as f32) as usize;
    sheet
        .dab
        .iter()
        .filter(fits)
        .nth(index.min(count.saturating_sub(1)))
}

/// Calls `place` with the pieces of a smear `ratio` thicknesses long and the
/// length of each. They are stretched alike so that they fit exactly.
pub(super) fn lay(
    sheet: &SmearSheet,
    flow: Flow,
    ratio: f32,
    seed: Seed,
    mut place: impl FnMut(&'static Cell, f32),
) {
    let (Some(start), Some(end), Some(long), Some(short)) = (
        seed.pick(START, sheet.start),
        seed.pick(END, sheet.end),
        sheet.long.first(),
        sheet.short.first(),
    ) else {
        return;
    };
    let (long, short) = (flow.share(long), flow.share(short));
    let ends = flow.share(start) + flow.share(end);
    let body = (ratio - ends).max(0.0);
    let mut longs = (body / long).floor();
    let mut shorts = ((body - longs * long) / short).round();
    if longs + shorts == 0.0 {
        shorts = 1.0;
    }
    let stretch = ratio / (ends + longs * long + shorts * short);
    place(start, flow.share(start) * stretch);
    let mut index = PIECES;
    while longs + shorts > 0.0 {
        let take_long = seed.roll(index) * (longs + shorts) < longs;
        let cells = if take_long {
            longs -= 1.0;
            sheet.long
        } else {
            shorts -= 1.0;
            sheet.short
        };
        if let Some(cell) = seed.pick(index + 1, cells) {
            place(cell, flow.share(cell) * stretch);
        }
        index += 2;
    }
    place(end, flow.share(end) * stretch);
}
