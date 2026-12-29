//! From the channels of a sheet to the color of the blood.

use gpui::{Hsla, Rgba};

use super::config::*;
use super::types::Ink;

const DEGREES: f32 = 360.0;
const MIDDLE: f32 = 0.5;

/// Degrees, past 360 or not, as a gpui hue.
pub(super) fn turn(degrees: f32) -> f32 {
    (degrees / DEGREES).rem_euclid(1.0)
}

/// Colors by tone, from thick to thin, with the reflection to lay over them.
pub(super) struct Ramp {
    tones: [[f32; 3]; TONES],
    gloss: [f32; 3],
}

fn channels(color: Hsla) -> [f32; 3] {
    let Rgba { r, g, b, .. } = color.into();
    [r, g, b]
}

fn mix(from: [f32; 3], to: [f32; 3], share: f32) -> [f32; 3] {
    std::array::from_fn(|index| from[index] + (to[index] - from[index]) * share)
}

/// Darkest and brightest color of an ink.
pub(super) fn ends(ink: Ink) -> (Hsla, Hsla) {
    let base = ink.color;
    let at = |hue: f32, lightness: f32| Hsla {
        h: hue,
        l: lightness.clamp(0.0, 1.0),
        ..base
    };
    if !ink.wet {
        let (crack, plate) = DRY_LIGHTNESS;
        return (at(base.h, base.l * crack), at(base.h, base.l * plate));
    }
    let pale = ((base.l - MIDDLE) / MIDDLE).clamp(0.0, 1.0);
    let thick = THICK_LIGHTNESS.0 + (THICK_LIGHTNESS.1 - THICK_LIGHTNESS.0) * pale;
    let thin = base.l * THIN_LIGHTNESS.0 + THIN_LIGHTNESS.1;
    (
        at(turn(HUE_THICK), base.l * thick),
        // Pale blood stays under white, or its hue is lost.
        at(turn(HUE_THIN), thin.min(base.l + (1.0 - base.l) * MIDDLE)),
    )
}

/// Color of the lamp in wet blood.
pub(super) fn gloss() -> Hsla {
    let (saturation, lightness) = GLOSS;
    Hsla {
        h: turn(HUE_GLOSS),
        s: saturation,
        l: lightness,
        a: 1.0,
    }
}

impl Ramp {
    /// The ramp of `ink` over a sheet with as much blood above the tone `middle`
    /// as below. That tone gets the color of the ink itself.
    pub(super) fn new(ink: Ink, middle: f32) -> Self {
        let (dark, light) = ends(ink);
        let (dark, base, light) = (channels(dark), channels(ink.color), channels(light));
        let middle = middle.clamp(0.05, 0.95);
        let tones = std::array::from_fn(|index| {
            let tone = index as f32 / (TONES - 1) as f32;
            if tone < middle {
                mix(dark, base, tone / middle)
            } else {
                mix(base, light, (tone - middle) / (1.0 - middle))
            }
        });
        Self {
            tones,
            gloss: channels(gloss()),
        }
    }

    /// Blue, green and red of a tone under `gloss`, as gpui stores pictures.
    pub(super) fn bgr(&self, tone: u8, gloss: u8) -> [u8; 3] {
        let share = f32::from(gloss) / 255.0 * GLOSS_COVER;
        let [red, green, blue] = mix(self.tones[usize::from(tone)], self.gloss, share)
            .map(|channel| (channel * 255.0).round() as u8);
        [blue, green, red]
    }
}
