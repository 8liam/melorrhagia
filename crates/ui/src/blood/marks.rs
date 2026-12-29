//! Lines, boxes, splats and drips.

use gpui::{BorderStyle, Bounds, Pixels, Point, Window, fill, outline, point, px, size};

use super::bake::Brush;
use super::config::*;
use super::ribbon::polyline;
use super::seed::Seed;
use super::sheet::{DRIPS, SPLATS, Sheet};
use super::smear::drag;
use super::types::{Drips, Flow, Ink};

/// A line drawn by hand, of any length and direction. Level and upright lines
/// are sprites and cost next to nothing. Others are built once and kept.
pub fn stroke(
    from: Point<Pixels>,
    to: Point<Pixels>,
    width: Pixels,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let ink = ink.into();
    let room = width * STROKE_ROOM;
    let (across, down) = ((to.x - from.x).abs(), (to.y - from.y).abs());
    let corner = point(from.x.min(to.x), from.y.min(to.y));
    if down <= px(STROKE_LEVEL) {
        let place = Bounds::new(corner - point(px(0.0), room / 2.0), size(across, room));
        drag(place, Flow::Right, ink, seed, window);
    } else if across <= px(STROKE_LEVEL) {
        let place = Bounds::new(corner - point(room / 2.0, px(0.0)), size(room, down));
        drag(place, Flow::Up, ink, seed, window);
    } else {
        polyline(&[from, to], width, ink, seed, window);
    }
}

/// A box drawn by hand with four lines that do not quite meet. The lines run
/// along the inside of `bounds` and pass its corners by up to 2.5 px.
pub fn frame(
    bounds: Bounds<Pixels>,
    width: Pixels,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let ink = ink.into();
    if bounds.size.width < px(MIN_FRAME) || bounds.size.height < px(MIN_FRAME) {
        window.paint_quad(outline(bounds, ink.color, BorderStyle::Solid).border_widths(width));
        return;
    }
    let inside = bounds.dilate(-width / 2.0);
    let past = |roll| px(seed.between(roll, 0.0, FRAME_OVERSHOOT));
    let off = |roll| px(seed.between(roll, 0.0, FRAME_JITTER));
    let (left, right) = (inside.left() + off(0), inside.right() - off(1));
    let (top, bottom) = (inside.top() + off(2), inside.bottom() - off(3));
    let mut line = |part: u64, from: Point<Pixels>, to: Point<Pixels>| {
        stroke(from, to, width, ink, seed.part(part), window);
    };
    line(0, point(left - past(4), top), point(right + past(5), top));
    line(
        1,
        point(right, bottom + past(6)),
        point(right, top - past(7)),
    );
    line(
        2,
        point(left - past(8), bottom),
        point(right + past(9), bottom),
    );
    line(
        3,
        point(left, bottom + past(10)),
        point(left, top - past(11)),
    );
}

/// A drop that fell on `center`. `across` is the width of the whole splat with
/// the drops it threw, about twice the pool in its middle.
pub fn splat(
    center: Point<Pixels>,
    across: Pixels,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let ink = ink.into();
    let side = f32::from(across);
    if side <= 0.0 {
        return;
    }
    let place = Bounds::centered_at(center, size(across, across));
    if side < MIN_THICKNESS * 2.0 {
        let drop = Bounds::centered_at(center, size(across / 2.0, across / 2.0));
        window.paint_quad(fill(drop, ink.color).corner_radii(across / 4.0));
        return;
    }
    let off = |drawn: f32| (drawn / side).ln().abs();
    let Some(cell) = SPLATS
        .iter()
        .min_by(|a, b| off(a.side).total_cmp(&off(b.side)))
        .and_then(|sheet| seed.pick(0, sheet.cells))
    else {
        return;
    };
    if let Some(brush) = Brush::new(Sheet::Splat, ink, window) {
        brush.paint(cell, place, window);
    }
}

/// Blood that runs down from the top edge of `bounds` and no lower than its
/// bottom. Paint it after the mark it hangs from and in the same ink.
pub fn drips(
    bounds: Bounds<Pixels>,
    drips: Drips,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let amount = drips.amount.clamp(0.0, 1.0);
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    if amount <= 0.0 || width <= 0.0 || height <= 0.0 {
        return;
    }
    let Some(brush) = Brush::new(Sheet::Drip, ink.into(), window) else {
        return;
    };
    if !brush.shows(&bounds) {
        return;
    }
    let slots = (width / DRIP_ROOM).floor().max(1.0);
    let room = width / slots;
    for slot in 0..slots as u64 {
        let seed = seed.part(slot);
        if seed.roll(0) >= amount {
            continue;
        }
        let (Some(sheet), period) = (
            seed.pick(1, DRIPS),
            seed.between(2, DRIP_SECONDS.0, DRIP_SECONDS.1),
        ) else {
            continue;
        };
        let variant = (seed.roll(3) * sheet.foot.len() as f32) as usize;
        let (Some(foot), Some(trail), Some(head)) = (
            sheet.foot.get(variant),
            sheet.trail.get(variant),
            sheet.head.get(variant),
        ) else {
            continue;
        };
        let phase = (drips.time / period + seed.roll(4)).fract();
        let (grown, thin) = grown(phase);
        let full = sheet.width * seed.between(5, DRIP_WIDTH.0, DRIP_WIDTH.1);
        let wide = full * thin;
        let scale = wide / foot.width;
        // Never shorter than a foot and a head, so it can hang on any edge.
        let ends = (foot.height + head.height) * scale;
        let reach = height * seed.between(6, DRIP_REACH, 1.0) * grown;
        let squeeze = (reach / ends).min(1.0);
        if squeeze <= 0.0 || wide < MIN_DRIP {
            continue;
        }
        let middle = bounds.left() + px(room * (slot as f32 + seed.between(7, 0.25, 0.75)));
        let mut top = bounds.top();
        let mut piece = |cell, tall: f32| {
            let place = Bounds::new(
                point(middle - px(wide / 2.0), top),
                size(px(wide), px(tall)),
            );
            brush.paint(cell, place, window);
            top += px(tall);
        };
        piece(foot, foot.height * scale * squeeze);
        if reach > ends {
            piece(trail, reach - ends);
        }
        piece(head, head.height * scale * squeeze);
    }
}

/// Length and width of a drip at `phase` of its cycle, as shares of the full
/// ones. It starts fast, crawls, and thins out once it stopped.
pub(super) fn grown(phase: f32) -> (f32, f32) {
    let run = (phase / DRIP_RUNS).min(1.0);
    let length = 1.0 - (1.0 - run).powi(3);
    let after = ((phase - DRIP_RUNS) / (1.0 - DRIP_RUNS)).clamp(0.0, 1.0);
    (length, 1.0 - after * after)
}
