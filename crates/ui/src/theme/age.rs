//! Shows any color as blood of the theme on screen.

use std::cell::Cell;

use gpui::Hsla;

use super::config::{
    AGES, CLOT, FIRST_FOREIGN_HUE, FOREIGN_HUES, FULL_SATURATION, LIGHTNESS_SHARE,
    NEUTRAL_SATURATION, SERUM_HUES, STORED_LIGHTNESS, VENOUS_HUES, VENOUS_SHARE,
};
use super::types::BloodLight;

const DEGREES: f32 = 360.0;
const MIDDLE: f32 = 0.5;

thread_local! {
    /// The range of the theme on screen. Colors are asked for from paint code
    /// that has no `App` at hand.
    static LIGHT: Cell<BloodLight> = const { Cell::new(CLOT.blood) };
}

/// Shows project colors in the range of another theme from now on.
pub(super) fn show_in(light: BloodLight) {
    LIGHT.set(light);
}

/// `color` as blood. A color that is blood already stays as it is, unless it is
/// so light that it would be pink. The hue of any other picks its age from
/// [`AGES`], and its lightness and saturation move it a little from there, so
/// two colors that differ still differ.
pub fn aged(color: Hsla) -> Hsla {
    aged_in(color, LIGHT.get())
}

pub(super) fn aged_in(color: Hsla, light: BloodLight) -> Hsla {
    let hue = color.h.rem_euclid(1.0) * DEGREES;
    let foreign = hue - FIRST_FOREIGN_HUE;
    let range = light.arterial - light.clot;
    if !(0.0..=FOREIGN_HUES).contains(&foreign) {
        let venous = light.clot + range * VENOUS_SHARE;
        let top = venous + (light.serum - venous) * past(hue, SERUM_HUES);
        return Hsla {
            s: color.s.max(NEUTRAL_SATURATION),
            l: color.l.clamp(light.floor, top),
            ..color
        };
    }
    let place = foreign / FOREIGN_HUES * (AGES.len() - 1) as f32;
    let index = (place as usize).min(AGES.len() - 2);
    let share = place - index as f32;
    let mix = |from: f32, to: f32| from + (to - from) * share;
    let (from, to) = (AGES[index], AGES[index + 1]);
    let age = mix(from.0, to.0);
    let strength = (color.s / FULL_SATURATION).min(1.0);
    let (dark, bright) = STORED_LIGHTNESS;
    let stored = ((color.l - dark) / (bright - dark)).clamp(0.0, 1.0);
    let stored = stored * stored * (3.0 - 2.0 * stored);
    let shade = (mix(from.2, to.2) + LIGHTNESS_SHARE * (stored - MIDDLE)).clamp(0.0, 1.0);
    let top = VENOUS_SHARE + (1.0 - VENOUS_SHARE) * past(age, VENOUS_HUES);
    Hsla {
        h: (age / DEGREES).fract(),
        s: (mix(from.1, to.1) * strength).max(NEUTRAL_SATURATION),
        l: light.clot + range * shade * top,
        a: color.a,
    }
}

/// How far a blood hue in degrees lies past the first of `hues` on the way to
/// the second, from 0 to 1.
fn past(hue: f32, hues: (f32, f32)) -> f32 {
    let hue = if hue < DEGREES * MIDDLE {
        hue + DEGREES
    } else {
        hue
    };
    ((hue - hues.0) / (hues.1 - hues.0)).clamp(0.0, 1.0)
}
