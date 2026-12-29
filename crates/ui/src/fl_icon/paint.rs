//! Paints glyphs: as sprites from the atlas, or as plain shapes where there is
//! no app at hand to reach the atlas through.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

use gpui::{
    App, Bounds, FillOptions, FillRule, Hsla, Path, PathBuilder, PathStyle, Pixels, Point,
    SharedString, TransformationMatrix, Window, point, px, size,
};

use super::brush::{Contour, draw};
use super::config::*;
use super::types::{FlIcon, GridPoint};

/// An icon at exact bounds, as raw `f32` bits so it compares exactly.
type GlyphKey = (FlIcon, [u32; 4]);

/// A glyph as an SVG, and the name the atlas keeps its pixels under.
#[derive(Clone)]
struct Sprite {
    name: SharedString,
    svg: Rc<str>,
}

thread_local! {
    /// Built paths by icon and bounds. Glyphs mostly sit still between
    /// frames, so a repaint reuses the path instead of building it again.
    static BUILT: RefCell<HashMap<GlyphKey, Option<Path>>> = RefCell::default();
    /// Every glyph drawn so far. The atlas rasterizes each size of it once.
    static SPRITES: RefCell<HashMap<FlIcon, Sprite>> = RefCell::default();
}

/// Paints `icon` centered in `bounds` from the sprite atlas, which has one
/// picture for each size, wherever the glyph moves.
pub(super) fn paint_sprite(
    icon: FlIcon,
    bounds: Bounds<Pixels>,
    color: Hsla,
    window: &mut Window,
    cx: &App,
) {
    let sprite = SPRITES.with_borrow_mut(|sprites| {
        sprites
            .entry(icon)
            .or_insert_with(|| Sprite {
                name: format!("{SPRITE_PREFIX}{icon:?}").into(),
                svg: svg(icon).into(),
            })
            .clone()
    });
    let square = square(bounds);
    let painted = window.paint_svg(
        square.dilate(square.size.width * (BLEED / GRID)),
        sprite.name,
        Some(sprite.svg.as_bytes()),
        TransformationMatrix::unit(),
        color,
        cx,
    );
    if painted.is_err() {
        paint(icon, bounds, color, window);
    }
}

/// Paints `icon` centered in `bounds` as one path. Paths are binned again for
/// every frame, so this leaves out the thick and thin that sprites have.
fn paint(icon: FlIcon, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let corners = [
        bounds.origin.x,
        bounds.origin.y,
        bounds.size.width,
        bounds.size.height,
    ];
    let key = (icon, corners.map(|value| f32::from(value).to_bits()));
    let built = BUILT.with_borrow_mut(|built| {
        // Scrolling lists move glyphs to new bounds; start over rather than grow.
        if built.len() >= MAX_BUILT_GLYPHS && !built.contains_key(&key) {
            built.clear();
        }
        built
            .entry(key)
            .or_insert_with(|| silhouette(icon, bounds))
            .clone()
    });
    if let Some(path) = built {
        window.paint_path(path, color);
    }
}

/// The largest square centered in `bounds`.
fn square(bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    let side = bounds.size.width.min(bounds.size.height);
    let inset = (bounds.size - size(side, side)) / 2.0;
    Bounds::new(
        bounds.origin + point(inset.width, inset.height),
        size(side, side),
    )
}

/// The outer shape of the glyph as one path.
pub(super) fn silhouette(icon: FlIcon, bounds: Bounds<Pixels>) -> Option<Path> {
    let square = square(bounds);
    let scale = f32::from(square.size.width) / GRID;
    let marks = draw(&format!("{icon:?}"), icon.shapes());
    path(&marks.silhouette(), |[x, y]| {
        square.origin + point(px(x * scale), px(y * scale))
    })
}

fn path(contours: &[Contour], at: impl Fn(GridPoint) -> Point<Pixels>) -> Option<Path> {
    let mut path = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
        fill_rule: FillRule::NonZero,
    }));
    for contour in contours {
        for (index, (corner, end)) in curves(contour).enumerate() {
            if index == 0 {
                path.move_to(at(end));
            } else {
                path.curve_to(at(end), at(corner));
            }
        }
        path.close();
    }
    path.build().ok()
}

/// A closed curve through the middle of each side of `contour`, as control and
/// end points. The first end point is where it starts and stops.
fn curves(contour: &[GridPoint]) -> impl Iterator<Item = (GridPoint, GridPoint)> {
    let size = contour.len();
    (0..=size).map(move |index| {
        let (a, b) = (contour[index % size], contour[(index + 1) % size]);
        (a, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])
    })
}

/// The glyph as an SVG. Only its opacity counts: the caller's color fills it.
pub(super) fn svg(icon: FlIcon) -> String {
    let side = GRID + 2.0 * BLEED;
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-{BLEED} -{BLEED} {side} {side}">"#
    );
    let marks = draw(&format!("{icon:?}"), icon.shapes());
    for (opacity, contours) in marks.layers() {
        let mut data = String::new();
        for contour in contours {
            for (index, ([cx, cy], [x, y])) in curves(contour).enumerate() {
                // Writing to a string cannot fail.
                let _ = if index == 0 {
                    write!(data, "M{x:.0$} {y:.0$}", SPRITE_DECIMALS)
                } else {
                    write!(data, "Q{cx:.0$} {cy:.0$} {x:.0$} {y:.0$}", SPRITE_DECIMALS)
                };
            }
            data.push('Z');
        }
        let _ = write!(svg, r#"<path opacity="{opacity}" d="{data}"/>"#);
    }
    svg.push_str("</svg>");
    svg
}

impl FlIcon {
    /// Paints the glyph centered in `bounds` from inside a canvas, in one tone.
    /// [`FlGlyph`](super::FlGlyph) shows where the blood lies thick and thin.
    pub fn paint(self, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
        paint(self, bounds, color, window);
    }

    /// The glyph a channel or playlist track icon draws.
    pub const fn for_channel_icon(icon: studio_core::ChannelIcon) -> Self {
        use studio_core::ChannelIcon;
        match icon {
            ChannelIcon::Keys => Self::PianoRoll,
            ChannelIcon::Sample => Self::Sample,
            ChannelIcon::Drums => Self::Metronome,
            ChannelIcon::Synth => Self::Plug,
            ChannelIcon::Voice => Self::ArmRecord,
            ChannelIcon::Fx => Self::FxSlot,
            ChannelIcon::Steps => Self::StepGrid,
            ChannelIcon::Star => Self::Star,
        }
    }
}

/// Icon menu choices for channels and playlist tracks, with their names.
/// "None" goes back to the default glyph.
pub const CHANNEL_ICON_CHOICES: [(&str, Option<studio_core::ChannelIcon>); 9] = [
    ("None", None),
    ("Keys", Some(studio_core::ChannelIcon::Keys)),
    ("Sample", Some(studio_core::ChannelIcon::Sample)),
    ("Drums", Some(studio_core::ChannelIcon::Drums)),
    ("Synth", Some(studio_core::ChannelIcon::Synth)),
    ("Voice", Some(studio_core::ChannelIcon::Voice)),
    ("FX", Some(studio_core::ChannelIcon::Fx)),
    ("Steps", Some(studio_core::ChannelIcon::Steps)),
    ("Star", Some(studio_core::ChannelIcon::Star)),
];
