//! Marks both timelines and the other editors share: grid lines, the playhead,
//! resize handles, the marquee and names on blood of any lightness.

use std::ops::Range;

use gpui::{Bounds, ContentMask, Hsla, Pixels, Point, Window, fill, point, px, size};
use studio_ui::ThemeColors;
use studio_ui::blood::{self, Flow, Ink, Pulse, Seed};

use super::config::*;
use super::resize::ResizeEdge;
use super::snap::LineKind;
use super::types::quad;

/// An upright line of dried blood over `span` at `x`. It fades and swells in
/// lengths counted from `origin`, the top of the content, so it scrolls along
/// with it. The left edge stays on the pixel of `x`.
pub(crate) fn grid_line(
    x: Pixels,
    span: Range<Pixels>,
    origin: Pixels,
    kind: LineKind,
    color: Hsla,
    seed: Seed,
    window: &mut Window,
) {
    if span.end <= span.start {
        return;
    }
    let faintest = match kind {
        LineKind::Bar => GRID_BAR_FAINTEST,
        LineKind::Beat | LineKind::Step => GRID_FAINTEST,
    };
    let length = |at: Pixels| (f32::from(at - origin) / GRID_LENGTH).floor() as i64;
    // Lengths end somewhere in the first half of their room.
    let end_of = |index: i64| {
        let share = seed.part(1).roll(index as u64) * GRID_LENGTH_SHIFT;
        origin + px((index as f32 + share) * GRID_LENGTH)
    };
    for index in length(span.start)..=length(span.end) + 1 {
        let top = end_of(index - 1).max(span.start);
        let bottom = end_of(index).min(span.end);
        let strength = seed.roll(index as u64);
        let width = if kind == LineKind::Bar && strength > GRID_SWELLS {
            GRID_SWOLLEN
        } else {
            LINE
        };
        let place = Bounds::from_corners(point(x, top), point(x + px(width), bottom));
        let ink = color.opacity(faintest + (1.0 - faintest) * strength);
        quad(window, place, ink);
    }
}

/// The run of blood at the play position: a line over `track` with its middle
/// on the pixel column `x`, thickest where it starts. While blood flows, beads
/// run down it and what it passed dries behind it.
pub(crate) fn playhead(
    track: Bounds<Pixels>,
    x: f32,
    color: Hsla,
    pulse: Pulse,
    window: &mut Window,
) {
    let seed = Seed::of(PLAYHEAD_SEED);
    let column = track.left() + px(x.floor());
    window.with_content_mask(Some(ContentMask { bounds: track }), |window| {
        if pulse.flowing {
            window.paint_layer(|window| {
                for (index, (behind, opacity)) in PLAYHEAD_TRAIL.into_iter().enumerate() {
                    let streak = Bounds::new(
                        point(column - px(behind), track.top()),
                        size(px(PLAYHEAD_STREAK), track.size.height),
                    );
                    let ink = Ink::from(color).dried().opacity(opacity);
                    blood::dried_fill(streak, ink, seed.part(index as u64), window);
                }
            });
        }
        let run = column + px(LINE / 2.0);
        window.paint_layer(|window| {
            // The exact column, whole even where the run is thin.
            let line = Bounds::new(point(column, track.top()), size(px(LINE), track.size.height));
            quad(window, line, color);
            blood::stroke(
                point(run, track.bottom()),
                point(run, track.top()),
                px(PLAYHEAD_WIDTH),
                color,
                seed,
                window,
            );
            if !pulse.flowing {
                return;
            }
            for index in 0..PLAYHEAD_BEADS {
                let seed = seed.part(index);
                let period = PLAYHEAD_BEAD_SECONDS * (1.0 + seed.roll(0));
                let share = (pulse.time / period + seed.roll(1)).fract();
                let (width, length) = PLAYHEAD_BEAD;
                // Drops fall faster the longer they fall.
                let bottom = track.top() + track.size.height * (share * share);
                let bead = Bounds::new(
                    point(run - px(width / 2.0), bottom - px(length)),
                    size(px(width), px(length)),
                );
                blood::pool(bead, color, seed, window);
            }
        });
    });
}

/// The drop on the ruler that the playhead runs from. Its tip is on the pixel
/// column `x`.
pub(crate) fn play_marker(ruler: Bounds<Pixels>, x: f32, color: Hsla, window: &mut Window) {
    let middle = ruler.left() + px(x.floor() + LINE / 2.0);
    let half = px(PLAY_MARKER_WIDTH / 2.0);
    let drop = Bounds::from_corners(
        point(middle - half, ruler.bottom() - px(PLAY_MARKER_HEIGHT)),
        point(middle + half, ruler.bottom()),
    );
    blood::pool(drop, color, Seed::of(PLAYHEAD_SEED), window);
}

/// A line across the notes or clips where a cut goes.
pub(crate) fn cut_line(grid: Bounds<Pixels>, x: Pixels, color: Hsla, window: &mut Window) {
    let column = x.floor();
    let line = Bounds::new(
        point(column, grid.top()),
        size(px(LINE), grid.size.height),
    );
    quad(window, line, color);
    let run = column + px(LINE / 2.0);
    let ends = (point(run, grid.top()), point(run, grid.bottom()));
    let seed = Seed::of(CUT_SEED);
    blood::stroke(ends.0, ends.1, px(PLAYHEAD_WIDTH), color, seed, window);
}

/// The box a drag selects or zooms with: a thin wash in a drawn frame.
pub(crate) fn marquee(area: Bounds<Pixels>, colors: ThemeColors, window: &mut Window) {
    quad(window, area, colors.selection);
    let seed = Seed::of(MARQUEE_SEED);
    blood::frame(area, px(MARQUEE_LINE), colors.accent, seed, window);
}

/// The grip that shows on the edge of a note or clip under the pointer.
pub(crate) fn grip(bounds: Bounds<Pixels>, edge: ResizeEdge, color: Hsla, window: &mut Window) {
    let width = px(GRIP_WIDTH).min(bounds.size.width / 2.0);
    let left = match edge {
        ResizeEdge::Start => bounds.left(),
        ResizeEdge::End => bounds.right() - width,
    };
    let place = Bounds::new(point(left, bounds.top()), size(width, bounds.size.height));
    window.paint_quad(fill(place, color).corner_radii(width / 2.0));
}

/// What a name on blood is written with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Writing {
    pub(crate) ink: Hsla,
    /// Calm blood to lay under the name, without streaks and reflections.
    pub(crate) bed: Hsla,
}

/// Writing for a mark of color `face`. Pale serum on blood a little thicker
/// than the face, or dark ink when the face is too pale for that.
pub(crate) fn writing(face: Hsla, colors: &ThemeColors) -> Writing {
    let (a, b) = (colors.clip_ink, colors.clip_ink_inverse);
    let (pale, dark) = if a.l > b.l { (a, b) } else { (b, a) };
    // The lightness at which `ink` starts to read better than the other.
    let turned = |ink: Hsla, step: f32| {
        let mut bed = face;
        for _ in 0..WRITING_STEPS {
            if colors.ink_on(bed) == ink {
                break;
            }
            bed.l = (bed.l * step).clamp(0.0, 1.0);
        }
        bed
    };
    let deep = turned(pale, WRITING_DARKER);
    if deep.l >= face.l * WRITING_DEEPEST {
        let l = deep.l.min(face.l * WRITING_THICKER) * WRITING_THICKER;
        return Writing {
            ink: pale,
            bed: Hsla { l, ..deep },
        };
    }
    let thin = turned(dark, 1.0 / WRITING_DARKER);
    Writing {
        ink: dark,
        bed: Hsla {
            l: thin.l + (1.0 - thin.l) * WRITING_THINNER,
            ..thin
        },
    }
}

/// Smooth chance between -1 and 1 along a line, with a knot every unit.
pub(crate) fn wander(seed: Seed, at: f32) -> f32 {
    let knot = at.floor();
    let share = at - knot;
    let ease = share * share * (3.0 - 2.0 * share);
    let value = |knot: f32| seed.roll(knot as i64 as u64) * 2.0 - 1.0;
    let (from, to) = (value(knot), value(knot + 1.0));
    from + (to - from) * ease
}

/// A round drop with its middle on `center`.
pub(crate) fn bead(
    center: Point<Pixels>,
    side: Pixels,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let place = Bounds::centered_at(center, size(side, side));
    blood::pool(place, ink, seed, window);
}

/// A run that stands on the bottom of `bar` with a drop on its top edge, for
/// the event lane. The middle of the drop is the value.
pub(crate) fn standing_drip(
    bar: Bounds<Pixels>,
    head: Bounds<Pixels>,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let ink = ink.into();
    blood::smear(bar, Flow::Up, ink, seed, window);
    blood::pool(head, ink, seed, window);
}

#[cfg(test)]
mod tests {
    use super::*;
    use studio_ui::{Theme, set_theme, theme};

    /// WCAG contrast of two opaque colors.
    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let luminance = |color: Hsla| {
            let color = gpui::Rgba::from(color);
            let linear = |channel: f32| {
                if channel <= 0.040_45 {
                    channel / 12.92
                } else {
                    ((channel + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
        };
        let (a, b) = (luminance(a) + 0.05, luminance(b) + 0.05);
        a.max(b) / a.min(b)
    }

    #[gpui::test]
    fn names_read_on_every_project_color(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            gpui::init(cx);
            studio_ui::init(cx);
            for choice in studio_core::ThemeChoice::ALL {
                set_theme(choice, cx);
                let colors = theme(cx).colors;
                let stored = (0..12).flat_map(|hue| {
                    (0..=10).map(move |light| {
                        let color = gpui::hsla(hue as f32 / 12.0, 0.7, light as f32 / 10.0, 1.0);
                        let color = gpui::Rgba::from(color);
                        let byte = |channel: f32| (channel * 255.0).round() as u32;
                        studio_core::Rgb(
                            byte(color.r) << 16 | byte(color.g) << 8 | byte(color.b),
                        )
                    })
                });
                let faces = stored
                    .map(Theme::project_color)
                    .chain([colors.note, colors.note_selected, colors.clip_audio]);
                for face in faces {
                    let Writing { ink, bed } = writing(face, &colors);
                    let ratio = contrast(ink, bed);
                    assert!(ratio >= 4.5, "{choice:?} {face:?}: {ratio}");
                }
            }
        });
    }

    #[test]
    fn a_wandering_line_is_smooth_and_repeats() {
        let seed = Seed::of("line");
        for step in 0..200 {
            let at = step as f32 * 0.1;
            let value = wander(seed, at);
            assert!((-1.0..=1.0).contains(&value));
            assert_eq!(value, wander(seed, at));
            assert!((value - wander(seed, at + 0.01)).abs() < 0.05);
        }
    }
}
