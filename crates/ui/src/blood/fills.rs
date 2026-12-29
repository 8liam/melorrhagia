//! Pools and surfaces that reach every edge.

use gpui::{Bounds, Pixels, Window, fill, point, px, size};

use super::bake::Brush;
use super::config::{MIN_POOL_CORNER, STAIN_ALPHA, STAIN_SCALE};
use super::seed::Seed;
use super::sheet::{POOL_CORNER, POOL_GAP, POOL_SCALE, POOL_SIDE, POOL_VARIANTS, Sheet, TILE};
use super::types::{Cell, Ink};
use crate::ThemeColors;

/// A thick puddle with a glossy rim that fills `bounds` to every edge, for
/// buttons, caps, keys and anything raised. The middle is calm, so text reads
/// on it.
pub fn pool(bounds: Bounds<Pixels>, ink: impl Into<Ink>, seed: Seed, window: &mut Window) {
    let ink = ink.into();
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let corner = POOL_CORNER.min(width / 2.0).min(height / 2.0);
    if corner < MIN_POOL_CORNER {
        window.paint_quad(fill(bounds, ink.color).corner_radii(px(corner)));
        return;
    }
    let Some(brush) = Brush::new(Sheet::Pool, ink, window) else {
        return;
    };
    if !brush.shows(&bounds) {
        return;
    }
    let edge = POOL_SIDE - 2.0 * POOL_CORNER;
    let mut rolls = 0;
    // A piece in logical pixels of the drawn pool, from any of the pools.
    let mut cell = |x: f32, y: f32, wide: f32, tall: f32| {
        rolls += 1;
        let pool = (seed.roll(rolls) * POOL_VARIANTS as f32).floor();
        let left = pool * (POOL_SIDE * POOL_SCALE + POOL_GAP);
        Cell {
            x: left + x * POOL_SCALE,
            y: y * POOL_SCALE,
            width: wide * POOL_SCALE,
            height: tall * POOL_SCALE,
        }
    };
    let far = POOL_CORNER + edge;
    let inner = size(width - 2.0 * corner, height - 2.0 * corner);
    let mut paint = |cell: Cell, x: f32, y: f32, wide: f32, tall: f32| {
        let place = Bounds::new(
            bounds.origin + point(px(x), px(y)),
            size(px(wide), px(tall)),
        );
        brush.paint(&cell, place, window);
    };
    for (from_x, x) in [(0.0, 0.0), (far, width - corner)] {
        for (from_y, y) in [(0.0, 0.0), (far, height - corner)] {
            let piece = cell(from_x, from_y, POOL_CORNER, POOL_CORNER);
            paint(piece, x, y, corner, corner);
        }
    }
    // Edges repeat rather than stretch, so their wobble keeps its size.
    let natural = edge * corner / POOL_CORNER;
    if inner.width > 0.0 {
        let count = (inner.width / natural).round().max(1.0);
        let wide = inner.width / count;
        for index in 0..count as usize {
            let x = corner + wide * index as f32;
            for (from_y, y) in [(0.0, 0.0), (far, height - corner)] {
                let piece = cell(POOL_CORNER, from_y, edge, POOL_CORNER);
                paint(piece, x, y, wide, corner);
            }
        }
    }
    if inner.height > 0.0 {
        let count = (inner.height / natural).round().max(1.0);
        let tall = inner.height / count;
        for index in 0..count as usize {
            let y = corner + tall * index as f32;
            for (from_x, x) in [(0.0, 0.0), (far, width - corner)] {
                let piece = cell(from_x, POOL_CORNER, POOL_CORNER, edge);
                paint(piece, x, y, corner, tall);
            }
        }
    }
    if inner.width > 0.0 && inner.height > 0.0 {
        let middle = cell(POOL_CORNER, POOL_CORNER, edge, edge);
        paint(middle, corner, corner, inner.width, inner.height);
    }
}

/// Repeats a tile over `bounds`, moved by the seed.
fn tiled(
    bounds: Bounds<Pixels>,
    sheet: Sheet,
    scale: f32,
    ink: Ink,
    seed: Seed,
    window: &mut Window,
) {
    if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
        return;
    }
    let Some(brush) = Brush::new(sheet, ink, window) else {
        return;
    };
    let side = TILE * scale;
    // Whole picture pixels, so a tile starts on one.
    let shift = |roll| (seed.roll(roll) * TILE).floor();
    let first = (shift(0), shift(1));
    let mut y = -first.1 * scale;
    while y < f32::from(bounds.size.height) {
        let mut x = -first.0 * scale;
        while x < f32::from(bounds.size.width) {
            let tile = Bounds::new(
                bounds.origin + point(px(x), px(y)),
                size(px(side), px(side)),
            );
            let place = tile.intersect(&bounds);
            // The sheet has a border of one pixel round the tile.
            let cell = Cell {
                x: 1.0 + f32::from(place.left() - tile.left()) / scale,
                y: 1.0 + f32::from(place.top() - tile.top()) / scale,
                width: f32::from(place.size.width) / scale,
                height: f32::from(place.size.height) / scale,
            };
            brush.paint(&cell, place, window);
            x += side;
        }
        y += side;
    }
}

/// The surface of a full basin over all of `bounds`, with straight edges:
/// large wet areas such as a drop target or a progress bar.
pub fn wet_fill(bounds: Bounds<Pixels>, ink: impl Into<Ink>, seed: Seed, window: &mut Window) {
    let ink = Ink::wet(ink.into().color);
    tiled(bounds, Sheet::Wet, 1.0, ink, seed, window);
}

/// A dried, cracked film over all of `bounds`, with straight edges: wells,
/// grooves and disabled areas.
pub fn dried_fill(bounds: Bounds<Pixels>, ink: impl Into<Ink>, seed: Seed, window: &mut Window) {
    let ink = Ink::dry(ink.into().color);
    tiled(bounds, Sheet::Wet, 1.0, ink, seed, window);
}

/// Old stains over a panel that already has its background. They stay close
/// enough to the panel for text to keep its contrast.
pub fn backdrop(bounds: Bounds<Pixels>, colors: &ThemeColors, seed: Seed, window: &mut Window) {
    let ink = stain(colors);
    tiled(bounds, Sheet::Stain, STAIN_SCALE, ink, seed, window);
}

/// Ink of the stains on a panel.
pub(super) fn stain(colors: &ThemeColors) -> Ink {
    let alpha = if colors.panel.l > colors.text.l {
        STAIN_ALPHA.1
    } else {
        STAIN_ALPHA.0
    };
    Ink::wet(colors.muted.opacity(alpha))
}
