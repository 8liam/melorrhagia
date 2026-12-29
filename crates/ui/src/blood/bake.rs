//! Sheets read from the binary once and colored the first time an ink needs
//! them. gpui then keeps each colored sheet in its atlas, so a mark costs a
//! few sprites and no drawing.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{Bounds, Corners, Pixels, RenderImage, Rgba, Window, point, px, size};
use image::{Frame, ImageFormat, RgbaImage};

use super::config::{ALPHA_LEVELS, INK_LEVELS, MAX_BAKED_BYTES, TONES};
use super::ramp::Ramp;
use super::sheet::Sheet;
use super::types::{Cell, Ink};

/// A sheet and an ink, rounded to a few levels.
type Key = (Sheet, [u8; 4], bool);

struct Drawn {
    picture: RgbaImage,
    /// The tone in the middle of all tones of the wet and of the dried mark,
    /// weighted by coverage. It gets the color of the ink.
    wet_middle: f32,
    dry_middle: f32,
}

struct Baked {
    image: Arc<RenderImage>,
    bytes: usize,
    used: u64,
}

#[derive(Default)]
struct Shelf {
    drawn: HashMap<Sheet, Option<Rc<Drawn>>>,
    baked: HashMap<Key, Baked>,
    bytes: usize,
    clock: u64,
}

thread_local! {
    static SHELF: RefCell<Shelf> = RefCell::default();
}

fn read(sheet: Sheet) -> Option<Drawn> {
    let picture = match image::load_from_memory_with_format(sheet.png(), ImageFormat::Png) {
        Ok(picture) => picture.into_rgba8(),
        Err(error) => {
            tracing::error!(%error, ?sheet, "could not read a blood sheet");
            return None;
        }
    };
    let (mut wet, mut dry) = ([0_u64; TONES], [0_u64; TONES]);
    for pixel in picture.pixels() {
        let [tone, _, dried, alpha] = pixel.0;
        wet[usize::from(tone)] += u64::from(alpha);
        dry[usize::from(dried)] += u64::from(alpha);
    }
    Some(Drawn {
        picture,
        wet_middle: middle(&wet),
        dry_middle: middle(&dry),
    })
}

/// The tone with as much blood above it as below, from 0 to 1.
fn middle(amounts: &[u64; TONES]) -> f32 {
    let half = amounts.iter().sum::<u64>() / 2;
    let mut below = 0;
    let index = amounts.iter().position(|amount| {
        below += amount;
        below > half
    });
    index.unwrap_or_default() as f32 / (TONES - 1) as f32
}

fn round(value: f32, levels: f32) -> f32 {
    (value.clamp(0.0, 1.0) * levels).round()
}

fn color(drawn: &Drawn, ink: Ink) -> RgbaImage {
    let middle = if ink.wet {
        drawn.wet_middle
    } else {
        drawn.dry_middle
    };
    let ramp = Ramp::new(ink, middle);
    let mut picture = drawn.picture.clone();
    for pixel in picture.pixels_mut() {
        let [tone, gloss, dried, alpha] = pixel.0;
        if alpha == 0 {
            continue;
        }
        let [blue, green, red] = if ink.wet {
            ramp.bgr(tone, gloss)
        } else {
            ramp.bgr(dried, 0)
        };
        pixel.0 = [
            blue,
            green,
            red,
            (f32::from(alpha) * ink.color.a).round() as u8,
        ];
    }
    picture
}

impl Shelf {
    fn image(&mut self, sheet: Sheet, ink: Ink) -> Option<Arc<RenderImage>> {
        let rounded: Rgba = ink.color.into();
        let steps = [
            round(rounded.r, INK_LEVELS),
            round(rounded.g, INK_LEVELS),
            round(rounded.b, INK_LEVELS),
            round(rounded.a, ALPHA_LEVELS),
        ];
        self.clock += 1;
        let key = (sheet, steps.map(|step| step as u8), ink.wet);
        if let Some(baked) = self.baked.get_mut(&key) {
            baked.used = self.clock;
            return Some(baked.image.clone());
        }
        let drawn = self
            .drawn
            .entry(sheet)
            .or_insert_with(|| read(sheet).map(Rc::new))
            .clone()?;
        let [r, g, b, a] = steps;
        let ink = Ink {
            color: Rgba {
                r: r / INK_LEVELS,
                g: g / INK_LEVELS,
                b: b / INK_LEVELS,
                a: a / ALPHA_LEVELS,
            }
            .into(),
            ..ink
        };
        let picture = color(&drawn, ink);
        let bytes = picture.as_raw().len();
        self.make_room(bytes);
        self.bytes += bytes;
        let image = Arc::new(RenderImage::new(vec![Frame::new(picture)]));
        self.baked.insert(
            key,
            Baked {
                image: image.clone(),
                bytes,
                used: self.clock,
            },
        );
        Some(image)
    }

    /// Drops the sheets not used longest. gpui frees their place in the atlas
    /// once nothing holds them.
    fn make_room(&mut self, bytes: usize) {
        while self.bytes + bytes > MAX_BAKED_BYTES {
            let oldest = self
                .baked
                .iter()
                .min_by_key(|(_, baked)| baked.used)
                .map(|(key, _)| *key);
            let Some(gone) = oldest.and_then(|key| self.baked.remove(&key)) else {
                return;
            };
            self.bytes -= gone.bytes;
        }
    }
}

/// A sheet in one ink, ready to paint pieces of.
pub(super) struct Brush {
    image: Arc<RenderImage>,
    width: f32,
    height: f32,
    visible: Bounds<Pixels>,
}

impl Brush {
    /// `None` when nothing would show.
    pub(super) fn new(sheet: Sheet, ink: Ink, window: &Window) -> Option<Self> {
        if ink.color.a <= 0.0 {
            return None;
        }
        let image = SHELF.with_borrow_mut(|shelf| shelf.image(sheet, ink))?;
        let sides = image.size(0);
        Some(Self {
            image,
            width: i32::from(sides.width) as f32,
            height: i32::from(sides.height) as f32,
            visible: window.content_mask().bounds,
        })
    }

    pub(super) fn shows(&self, place: &Bounds<Pixels>) -> bool {
        self.visible.intersects(place)
    }

    /// Paints `cell` over `place`, stretched to fit.
    pub(super) fn paint(&self, cell: &Cell, place: Bounds<Pixels>, window: &mut Window) {
        if !self.shows(&place) || cell.width <= 0.0 || cell.height <= 0.0 {
            return;
        }
        let across = place.size.width / cell.width;
        let down = place.size.height / cell.height;
        let whole = Bounds::new(
            place.origin - point(across * cell.x, down * cell.y),
            size(across * self.width, down * self.height),
        );
        let painted = window.paint_image(
            place,
            whole,
            Corners::all(px(0.0)),
            self.image.clone(),
            0,
            false,
        );
        if let Err(error) = painted {
            tracing::warn!(%error, "could not paint a blood mark");
        }
    }
}

#[cfg(test)]
pub(super) fn picture(sheet: Sheet, ink: Ink) -> Option<RgbaImage> {
    read(sheet).map(|drawn| color(&drawn, ink))
}

/// Bytes a new shelf holds after coloring the wet sheet in each of `inks`.
#[cfg(test)]
pub(super) fn shelved(inks: impl Iterator<Item = Ink>) -> usize {
    let mut shelf = Shelf::default();
    for ink in inks {
        shelf.image(Sheet::Wet, ink);
    }
    shelf.bytes
}
