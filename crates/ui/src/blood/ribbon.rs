//! Lines that bend: automation, EQ curves, knob arcs. A thin trail of wet
//! blood with a pool where it starts, built as paths once and kept while it
//! stands still.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{FillOptions, FillRule, Path, PathBuilder, PathStyle, Pixels, Point, Window, point, px};

use super::config::*;
use super::ramp::{ends, gloss};
use super::seed::Seed;
use super::types::Ink;

/// Which color of the ink a path takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Coat {
    /// The dark rim, seen on both sides of the core.
    Rim,
    /// The ink itself.
    Body,
    Gloss,
}

/// Paths of one ribbon in paint order.
type Built = Rc<[(Path, Coat)]>;

thread_local! {
    /// Built ribbons by a hash of their points, width and seed.
    static BUILT: RefCell<HashMap<Seed, Built>> = RefCell::default();
}

/// Parts of a ribbon's seed.
const WIDTH: u64 = 1;
const GLINT: u64 = 2;

/// A sample of a ribbon: its place, the way it leans and how far along it is.
#[derive(Clone, Copy)]
struct Sample {
    at: [f32; 2],
    normal: [f32; 2],
    along: f32,
}

/// A line through `points`, drawn in one go. For automation, envelopes and
/// spectra. Under 1.75 px wide it has no reflection.
pub fn polyline(
    points: &[Point<Pixels>],
    width: Pixels,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let ink = ink.into();
    let width = f32::from(width);
    if points.len() < 2 || width <= 0.0 || ink.color.a <= 0.0 {
        return;
    }
    let bits = |value: Pixels| f32::from(value).to_bits();
    let key = Seed::of((
        seed,
        width.to_bits(),
        ink.wet,
        points
            .iter()
            .map(|at| (bits(at.x), bits(at.y)))
            .collect::<Vec<_>>(),
    ));
    let built = BUILT.with_borrow_mut(|built| {
        // Moving lines never come back to their old places; start over.
        if built.len() >= MAX_BUILT_RIBBONS && !built.contains_key(&key) {
            built.clear();
        }
        built
            .entry(key)
            .or_insert_with(|| build(points, width, ink.wet, seed).into())
            .clone()
    });
    let (rim, _) = ends(ink);
    for (path, coat) in built.iter() {
        let color = match coat {
            Coat::Rim => rim,
            Coat::Body => ink.color,
            Coat::Gloss => gloss().opacity(ink.color.a),
        };
        window.paint_path(path.clone(), color);
    }
}

/// A curve over `from..=to`, sampled every few pixels. `at` gives the height
/// for an x, both in window coordinates. For EQ and filter responses.
pub fn curve(
    from: Pixels,
    to: Pixels,
    at: impl Fn(Pixels) -> Pixels,
    width: Pixels,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let span = f32::from(to - from);
    if span <= 0.0 {
        return;
    }
    let steps = (span / RIBBON_STEP).ceil().max(1.0) as usize;
    let points: Vec<_> = (0..=steps)
        .map(|step| {
            let x = from + (to - from) * (step as f32 / steps as f32);
            point(x, at(x))
        })
        .collect();
    polyline(&points, width, ink, seed, window);
}

/// Part of a circle from `start` to `end` radians, clockwise from the right as
/// on screen. For knob values and dials.
#[allow(
    clippy::too_many_arguments,
    reason = "a center, a radius and two angles are the shape itself"
)]
pub fn arc(
    center: Point<Pixels>,
    radius: Pixels,
    start: f32,
    end: f32,
    width: Pixels,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let length = f32::from(radius) * (end - start).abs();
    if length <= 0.0 {
        return;
    }
    let steps = (length / RIBBON_STEP).ceil().max(2.0) as usize;
    let points: Vec<_> = (0..=steps)
        .map(|step| {
            let angle = start + (end - start) * step as f32 / steps as f32;
            center + point(radius * angle.cos(), radius * angle.sin())
        })
        .collect();
    polyline(&points, width, ink, seed, window);
}

/// A whole circle drawn by hand: it starts anywhere and goes a little past
/// its start.
pub fn ring(
    center: Point<Pixels>,
    radius: Pixels,
    width: Pixels,
    ink: impl Into<Ink>,
    seed: Seed,
    window: &mut Window,
) {
    let start = seed.roll(0) * std::f32::consts::TAU;
    let end = start + std::f32::consts::TAU + RING_OVERLAP;
    arc(center, radius, start, end, width, ink, seed, window);
}

/// Points along the line every few pixels, its corners among them.
fn samples(points: &[Point<Pixels>]) -> Vec<Sample> {
    let mut places: Vec<([f32; 2], f32)> = Vec::new();
    let mut along = 0.0;
    for pair in points.windows(2) {
        let [from, to] = pair else { continue };
        let from = [f32::from(from.x), f32::from(from.y)];
        let to = [f32::from(to.x), f32::from(to.y)];
        let length = (to[0] - from[0]).hypot(to[1] - from[1]);
        if !length.is_finite() || length <= f32::EPSILON {
            continue;
        }
        if places.is_empty() {
            places.push((from, 0.0));
        }
        let steps = (length / RIBBON_STEP).ceil().max(1.0) as usize;
        for step in 1..=steps {
            let share = step as f32 / steps as f32;
            let at = std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * share);
            places.push((at, along + length * share));
        }
        along += length;
    }
    let last = places.len().saturating_sub(1);
    places
        .iter()
        .enumerate()
        .map(|(index, (at, along))| {
            let (before, _) = places[index.saturating_sub(1)];
            let (after, _) = places[(index + 1).min(last)];
            let way = [after[0] - before[0], after[1] - before[1]];
            let length = way[0].hypot(way[1]).max(f32::EPSILON);
            Sample {
                at: *at,
                normal: [-way[1] / length, way[0] / length],
                along: *along,
            }
        })
        .collect()
}

/// The outline of the band around `line`, moved by `shift` down and right.
fn band(line: &[Sample], half: impl Fn(&Sample) -> f32, shift: f32) -> Option<Path> {
    if line.len() < 2 {
        return None;
    }
    let side = |sample: &Sample, sign: f32| {
        let reach = half(sample) * sign;
        point(
            px(sample.at[0] + sample.normal[0] * reach + shift * MIDDLE),
            px(sample.at[1] + sample.normal[1] * reach + shift),
        )
    };
    let outline: Vec<_> = line
        .iter()
        .map(|sample| side(sample, 1.0))
        .chain(line.iter().rev().map(|sample| side(sample, -1.0)))
        .collect();
    // Tight bends fold the band over itself, which must stay filled.
    let mut path = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
        fill_rule: FillRule::NonZero,
    }));
    path.add_polygon(&outline, true);
    path.build().ok()
}

const MIDDLE: f32 = 0.5;

fn build(points: &[Point<Pixels>], width: f32, wet: bool, seed: Seed) -> Vec<(Path, Coat)> {
    let line = samples(points);
    let Some(total) = line.last().map(|sample| sample.along) else {
        return Vec::new();
    };
    let wobble = seed.part(WIDTH);
    let (thin, thick) = RIBBON_WIDTH;
    // Short marks keep most of their width, or a knob at rest would vanish.
    let taper = (width * RIBBON_TAPER).min(total * MIDDLE);
    let half = |sample: &Sample| {
        let noise = wobble.wander(sample.along / (width * RIBBON_KNOT)) * MIDDLE + MIDDLE;
        let pool = (1.0 - sample.along / (width * RIBBON_POOL)).max(0.0);
        let left = ((total - sample.along) / taper).clamp(0.0, 1.0);
        let dry = RIBBON_TIP + (1.0 - RIBBON_TIP) * left.sqrt();
        width * MIDDLE * (thin + (thick - thin) * noise + RIBBON_SWELL * pool) * dry
    };
    if !wet || width < MIN_CORE_WIDTH {
        return band(&line, half, 0.0)
            .map(|path| (path, Coat::Body))
            .into_iter()
            .collect();
    }
    let mut built = Vec::new();
    built.extend(band(&line, half, 0.0).map(|path| (path, Coat::Rim)));
    let core = |sample: &Sample| half(sample) * CORE_WIDTH;
    built.extend(band(&line, core, width * CORE_SHIFT).map(|path| (path, Coat::Body)));
    let glint = seed.part(GLINT);
    let shine = |sample: &Sample| glint.wander(sample.along / (width * GLINT_KNOT)) - GLINT_ABOVE;
    let spark = |sample: &Sample| width * MIDDLE * GLINT_WIDTH * shine(sample).max(0.0).sqrt();
    built.extend(
        line.split(|sample| shine(sample) <= 0.0)
            .filter_map(|run| band(run, spark, -width * GLINT_SHIFT))
            .map(|path| (path, Coat::Gloss)),
    );
    built
}
