//! Shows any color as blood: its hue picks the age, its lightness stays.

use gpui::Hsla;

use super::config::{AGES, FIRST_FOREIGN_HUE, FOREIGN_HUES, FULL_SATURATION, NEUTRAL_SATURATION};

const DEGREES: f32 = 360.0;

/// `color` in the hues of blood, from [`AGES`]. Blood keeps its own hue. The
/// other hues walk one path through fresh and dried blood, so two colors that
/// differ in hue still differ.
pub fn aged(color: Hsla) -> Hsla {
    let hue = color.h.rem_euclid(1.0) * DEGREES;
    let foreign = hue - FIRST_FOREIGN_HUE;
    if !(0.0..=FOREIGN_HUES).contains(&foreign) {
        return Hsla {
            s: color.s.max(NEUTRAL_SATURATION),
            ..color
        };
    }
    let place = foreign / FOREIGN_HUES * (AGES.len() - 1) as f32;
    let index = (place as usize).min(AGES.len() - 2);
    let share = place - index as f32;
    let ((from_hue, from_saturation), (to_hue, to_saturation)) = (AGES[index], AGES[index + 1]);
    let saturation = from_saturation + (to_saturation - from_saturation) * share;
    let strength = (color.s / FULL_SATURATION).min(1.0);
    Hsla {
        h: ((from_hue + (to_hue - from_hue) * share) / DEGREES).fract(),
        s: (saturation * strength).max(NEUTRAL_SATURATION),
        ..color
    }
}
