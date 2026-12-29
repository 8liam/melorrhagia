//! Draws shapes the way a fingertip dipped in blood would.
//!
//! A stroke lands wet, runs dry until only the ridges of the finger mark, and
//! either lifts or rests in a pool. All irregularity comes from a seed made of
//! the glyph's name, so a glyph looks the same wherever and whenever it is
//! painted.

use std::f32::consts::TAU;

use super::config::*;
use super::types::{GridPoint, Ink, Shape};

/// A closed outline, in grid units.
pub(super) type Contour = Vec<GridPoint>;

/// Outlines to fill with the nonzero rule, by how thick the blood lies.
#[derive(Debug, Default)]
pub(super) struct Marks {
    /// Reaches everywhere any blood does.
    film: Vec<Contour>,
    flesh: Vec<Contour>,
    wet: Vec<Contour>,
}

impl Marks {
    /// The outer shape of the glyph, without thick and thin, and with only as
    /// many points as show at the size of a line of text.
    pub(super) fn silhouette(&self) -> Vec<Contour> {
        let thinned = |ring: &Contour| ring.iter().copied().step_by(SILHOUETTE_STRIDE).collect();
        self.film.iter().map(thinned).collect()
    }

    /// A pool with nothing around it.
    fn drop(&mut self, outline: Contour) {
        self.film.push(outline.clone());
        self.wet.push(outline);
    }

    /// Each thickness with its opacity, in painting order.
    pub(super) fn layers(&self) -> [(f32, &[Contour]); 3] {
        [(FILM, &self.film), (FLESH, &self.flesh), (WET, &self.wet)]
    }
}

/// The marks of a glyph called `name`.
pub(super) fn draw(name: &str, shapes: &[Shape]) -> Marks {
    let mut marks = Marks::default();
    for (index, shape) in shapes.iter().enumerate() {
        let seed = Seed::of(name, index);
        match *shape {
            Shape::Line(points) => stroke(points, seed, STROKE, &mut marks),
            Shape::Arc(center, radius, from, to) => {
                stroke(&arc(center, radius, from, to), seed, STROKE, &mut marks);
            }
            Shape::Dashed(points) => dashed(points, seed, &mut marks),
            Shape::Polygon(points, ink) => closed(points, ink, seed, &mut marks),
            Shape::Rect([left, top], [right, bottom], ink) => {
                let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
                closed(&corners, ink, seed, &mut marks);
            }
            Shape::Circle(center, radius, ink) => {
                let mut points = arc(center, radius, 0.0, 360.0);
                points.pop();
                match ink {
                    Ink::Stroke => circle(center, &points, seed, &mut marks),
                    Ink::Fill => fill(&points, seed, &mut marks),
                }
            }
            Shape::Drip(start, length) => drip(start, length, seed, &mut marks),
        }
    }
    marks
}

/// Where a glyph's irregularity comes from.
#[derive(Clone, Copy)]
struct Seed(u32);

impl Seed {
    /// FNV-1a over the name and the number of the shape.
    fn of(name: &str, index: usize) -> Self {
        let text = format!("{name}{index}");
        Self(text.bytes().fold(0x811C_9DC5, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        }))
    }

    fn plus(self, salt: usize) -> Self {
        Self(self.0.wrapping_add(salt as u32))
    }

    /// A value from -1 to 1 for a whole number, always the same one.
    fn at(self, index: i32) -> f32 {
        let mut value = self.0 ^ (index as u32).wrapping_mul(0x9E37_79B1);
        value = (value ^ (value >> 16)).wrapping_mul(0x85EB_CA6B);
        value = (value ^ (value >> 13)).wrapping_mul(0xC2B2_AE35);
        value ^= value >> 16;
        (f64::from(value) / f64::from(u32::MAX)) as f32 * 2.0 - 1.0
    }

    /// Runs smoothly through those values.
    fn noise(self, x: f32) -> f32 {
        let cell = x.floor();
        let t = smooth(x - cell);
        lerp(self.at(cell as i32), self.at(cell as i32 + 1), t)
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn between(a: GridPoint, b: GridPoint, t: f32) -> GridPoint {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// 0 up to `from`, 1 from `to` on.
fn ramp(from: f32, to: f32, x: f32) -> f32 {
    smooth(((x - from) / (to - from)).clamp(0.0, 1.0))
}

/// 1 at `distance` 0, gone after about two `reach`.
fn swell(distance: f32, reach: f32) -> f32 {
    (-(distance / reach).powi(2)).exp()
}

fn distance(a: GridPoint, b: GridPoint) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The unit vector from `a` to `b`, or none where they meet.
fn direction(a: GridPoint, b: GridPoint) -> GridPoint {
    let length = distance(a, b);
    if length > 0.0 {
        [(b[0] - a[0]) / length, (b[1] - a[1]) / length]
    } else {
        [0.0, 0.0]
    }
}

fn shifted(point: GridPoint, along: GridPoint, by: f32) -> GridPoint {
    [point[0] + along[0] * by, point[1] + along[1] * by]
}

/// The point `past` further than `b` on the way from `a`.
fn beyond(a: GridPoint, b: GridPoint, past: f32) -> GridPoint {
    shifted(b, direction(a, b), past)
}

/// Corner with the smallest and corner with the largest coordinates.
fn extent(points: &[GridPoint]) -> (GridPoint, GridPoint) {
    points
        .iter()
        .fold(([f32::MAX; 2], [f32::MIN; 2]), |(low, high), &[x, y]| {
            (
                [low[0].min(x), low[1].min(y)],
                [high[0].max(x), high[1].max(y)],
            )
        })
}

/// Twice the signed area.
fn area(ring: &[GridPoint]) -> f32 {
    ring.iter()
        .zip(ring.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum()
}

/// Turns `ring` to run clockwise, or counterclockwise. With all outlines one way
/// round, marks that overlap add up instead of cancelling.
fn wound(mut ring: Contour, clockwise: bool) -> Contour {
    if (area(&ring) > 0.0) != clockwise {
        ring.reverse();
    }
    ring
}

fn arc([x, y]: GridPoint, radius: f32, from: f32, to: f32) -> Contour {
    let steps = ((to - from).abs() / 360.0 * CIRCLE_SEGMENTS)
        .ceil()
        .max(1.0);
    (0..=steps as usize)
        .map(|step| {
            let angle = lerp(from, to, step as f32 / steps).to_radians();
            [x + radius * angle.cos(), y + radius * angle.sin()]
        })
        .collect()
}

/// Points about [`STEP`] apart along a line, both ends kept, and its length.
fn resample(points: &[GridPoint]) -> (Contour, f32) {
    let lengths: Vec<f32> = points.windows(2).map(|p| distance(p[0], p[1])).collect();
    let total: f32 = lengths.iter().sum();
    let count = ((total / STEP).ceil() as usize).max(MIN_STEPS);
    let (mut piece, mut before) = (0, 0.0);
    let line = (0..=count)
        .map(|index| {
            let at = total * index as f32 / count as f32;
            while piece + 1 < lengths.len() && before + lengths[piece] < at {
                before += lengths[piece];
                piece += 1;
            }
            let t = ((at - before) / lengths[piece].max(f32::EPSILON)).min(1.0);
            between(points[piece], points[piece + 1], t)
        })
        .collect();
    (line, total)
}

/// Rounds corners the way a fingertip has to.
fn soften(mut points: Contour, closed: bool) -> Contour {
    for _ in 0..SOFTEN_PASSES {
        let size = points.len();
        points = (0..size)
            .map(|i| {
                let point = points[i];
                if !closed && (i == 0 || i + 1 == size) {
                    return point;
                }
                let around = between(points[(i + size - 1) % size], points[(i + 1) % size], 0.5);
                between(point, around, 0.5)
            })
            .collect();
    }
    points
}

/// Bends each long straight run a little.
fn bow(points: &[GridPoint], seed: Seed) -> Contour {
    let mut bent = vec![points[0]];
    for (index, run) in points.windows(2).enumerate() {
        let (a, b) = (run[0], run[1]);
        let length = distance(a, b);
        if length > BOW_FROM {
            let bend = seed.at(index as i32) * (length * BOW).min(MAX_BOW);
            let [x, y] = direction(a, b);
            bent.extend((1..BOW_PIECES).map(|piece| {
                let t = piece as f32 / BOW_PIECES as f32;
                shifted(between(a, b, t), [-y, x], bend * (t * TAU / 2.0).sin())
            }));
        }
        bent.push(b);
    }
    bent
}

fn normals(points: &[GridPoint]) -> Contour {
    (0..points.len())
        .map(|i| {
            let [x, y] = direction(
                points[i.saturating_sub(1)],
                points[(i + 1).min(points.len() - 1)],
            );
            [-y, x]
        })
        .collect()
}

/// The outline around a line that is `left` and `right` wide at each point,
/// with round ends.
fn ribbon(spine: &[GridPoint], sides: &[GridPoint], left: &[f32], right: &[f32]) -> Contour {
    let last = spine.len() - 1;
    let cap = |i: usize, towards: f32| {
        let half = (left[i] + right[i]) / 2.0;
        let [x, y] = sides[i];
        [-50.0_f32, 0.0, 50.0].map(|angle| {
            let (sin, cos) = angle.to_radians().sin_cos();
            let out = shifted(spine[i], [y * towards, -x * towards], half * cos);
            shifted(out, sides[i], half * sin * towards)
        })
    };
    let mut outline = Vec::with_capacity(spine.len() * 2 + 6);
    outline.extend((0..=last).map(|i| shifted(spine[i], sides[i], -left[i])));
    outline.extend(cap(last, 1.0));
    outline.extend(
        (0..=last)
            .rev()
            .map(|i| shifted(spine[i], sides[i], right[i])),
    );
    outline.extend(cap(0, -1.0));
    wound(outline, true)
}

/// A bead of blood that sags a little.
fn bead(center: GridPoint, radius: f32, seed: Seed) -> Contour {
    let ring = (0..BEAD_POINTS)
        .map(|i| {
            let (sin, cos) = (TAU * i as f32 / BEAD_POINTS as f32).sin_cos();
            let reach = radius * (1.0 + 0.1 * seed.at(i as i32));
            let sag = if sin > 0.0 { 1.25 } else { 0.95 };
            [center[0] + reach * cos, center[1] + reach * sin * sag]
        })
        .collect();
    wound(ring, true)
}

/// One pass of the finger: wet where it lands, dry where it leaves.
fn stroke(points: &[GridPoint], seed: Seed, width: f32, marks: &mut Marks) {
    let (line, length) = resample(&bow(points, seed));
    let mut spine = soften(line, false);
    let sides = normals(&spine);
    let count = spine.len();
    let along = |i: usize| length * i as f32 / (count - 1) as f32;
    let fat = length < width * FAT;
    let pick = |(line, dab): (f32, f32)| if fat { dab } else { line };
    if !fat {
        for (i, point) in spine.iter_mut().enumerate() {
            let drift = DRIFT * seed.plus(1).noise(along(i) / 2.6);
            *point = shifted(*point, sides[i], drift);
        }
    }

    // The finger may stop before it lifts, and leave a pool.
    let rests = !fat && seed.at(77) > 0.3;
    let tail = (length * 0.5).min(MAX_TAIL);
    let half: Vec<f32> = (0..count)
        .map(|i| {
            let s = along(i);
            let landing = pick(LANDING) * swell(s, width * 0.75);
            let fading = ramp(length - tail, length, s);
            let lifting = if rests {
                RESTING * swell(length - s, width * 0.6) - RESTING_TAIL * fading
            } else {
                -pick(LIFTING) * fading
            };
            let pressure = PRESSURE * seed.plus(2).noise(s / 2.8);
            width / 2.0 * (1.0 + landing + lifting + pressure)
        })
        .collect();
    let edge = |salt: usize| -> Vec<f32> {
        (0..count)
            .map(|i| half[i] * (1.0 + 0.15 * seed.plus(salt).noise(along(i) / 1.7)))
            .collect()
    };
    let (left, right) = (edge(3), edge(5));
    marks.film.push(ribbon(&spine, &sides, &left, &right));

    // The fingertip is loaded for the first part. After that only its ridges
    // still carry blood, and they run out one by one.
    let loaded = if rests || fat { LOADED.0 } else { LOADED.1 } + 0.12 * seed.at(5);
    let dry = if length < DRY_FROM {
        count
    } else {
        ((count as f32 * loaded) as usize).clamp(3, count)
    };
    let inner = |edge: &[f32]| edge[..dry].iter().map(|w| w * 0.92).collect::<Vec<_>>();
    marks.flesh.push(ribbon(
        &spine[..dry],
        &sides[..dry],
        &inner(&left),
        &inner(&right),
    ));
    if dry < count {
        for (index, [offset, share, reach]) in RIDGES.into_iter().enumerate() {
            let begin = dry - 2;
            let stop = if rests {
                count
            } else {
                let reach = reach * (0.85 + 0.15 * seed.at(30 + index as i32));
                let reached = dry + ((count - dry) as f32 * reach) as usize;
                reached.max(begin + 3).min(count)
            };
            let thinning = if rests { 0.0 } else { 0.6 } / (stop - begin) as f32;
            let line: Contour = (begin..stop)
                .map(|i| shifted(spine[i], sides[i], half[i] * offset))
                .collect();
            let ridge: Vec<f32> = (begin..stop)
                .enumerate()
                .map(|(step, i)| {
                    let step = step as f32;
                    let uneven = 0.35 * seed.plus(40 + index).noise(step / 4.0);
                    half[i] * share * (1.0 - thinning * step + uneven)
                })
                .collect();
            marks
                .flesh
                .push(ribbon(&line, &sides[begin..stop], &ridge, &ridge));
        }
    }

    let reach = (((length * 0.25).max(1.4) / STEP) as usize + 2).min(count);
    let thick: Vec<f32> = (0..reach)
        .map(|i| half[i] * lerp(0.86, 0.12, i as f32 / reach as f32))
        .collect();
    marks
        .wet
        .push(ribbon(&spine[..reach], &sides[..reach], &thick, &thick));
    if rests {
        let radius = half[count - 1] * 0.92;
        marks.wet.push(bead(spine[count - 1], radius, seed.plus(9)));
    }
}

fn closed(points: &[GridPoint], ink: Ink, seed: Seed, marks: &mut Marks) {
    match ink {
        Ink::Stroke => outline(points, seed, marks),
        Ink::Fill => fill(points, seed, marks),
    }
}

/// A circle that winds outwards and laps its own start.
fn circle(center: GridPoint, points: &[GridPoint], seed: Seed, marks: &mut Marks) {
    let size = points.len();
    let last = size + LAP - 1;
    let ring: Contour = (0..=last)
        .map(|i| {
            let grow = lerp(WINDING.0, WINDING.1, i as f32 / last as f32);
            between(center, points[(i + size * 5 / 8) % size], grow)
        })
        .collect();
    stroke(&ring, seed, STROKE, marks);
}

/// A closed outline whose corners do not quite meet.
fn outline(points: &[GridPoint], seed: Seed, marks: &mut Marks) {
    let size = points.len();
    let (low, high) = extent(points);
    let span = (high[0] - low[0]).min(high[1] - low[1]);
    let width = STROKE.min(span * OUTLINE_SHARE);
    let mut ring = points.to_vec();
    ring.push(points[0]);
    let around: f32 = ring.windows(2).map(|p| distance(p[0], p[1])).sum();
    if size > MAX_CORNERS || around < TWO_STROKES_FROM {
        ring[size] = beyond(ring[size - 1], ring[size], 0.5 * seed.at(60));
        stroke(&ring, seed, width, marks);
        return;
    }
    // Two strokes from the same corner, one down each side.
    let turn = size / 2;
    let mut one = ring[..=turn].to_vec();
    let mut two: Contour = ring[turn..].iter().rev().copied().collect();
    one[turn] = beyond(one[turn - 1], one[turn], 0.45 + 0.4 * seed.at(61));
    let end = two.len() - 1;
    two[end] = beyond(two[end - 1], two[end], 0.1 + 0.4 * seed.at(62));
    two[0] = beyond(two[1], two[0], 0.3 * seed.at(63));
    stroke(&one, seed, width, marks);
    stroke(&two, seed.plus(101), width, marks);
}

/// The edge of a filled shape as a puddle would hold it.
fn skin(points: &[GridPoint], seed: Seed, inset: f32, rough: f32) -> Contour {
    let mut ring = points.to_vec();
    ring.push(points[0]);
    let (mut ring, length) = resample(&ring);
    ring.pop();
    let ring = wound(soften(ring, true), true);
    let size = ring.len();
    // The noise runs around a circle so that it meets itself.
    let turn = length / 1.6 / TAU;
    (0..size)
        .map(|i| {
            let [x, y] = direction(ring[(i + size - 1) % size], ring[(i + 1) % size]);
            let (sin, cos) = (TAU * i as f32 / size as f32).sin_cos();
            let wave = seed.noise(40.0 + turn * cos) + seed.plus(1).noise(40.0 + turn * sin);
            shifted(ring[i], [y, -x], rough * wave - inset)
        })
        .collect()
}

/// A shape filled with the finger: thin inside, thick where it pooled at the rim.
fn fill(points: &[GridPoint], seed: Seed, marks: &mut Marks) {
    let (low, high) = extent(points);
    let (wide, tall) = (high[0] - low[0], high[1] - low[1]);
    let (short, long) = (wide.min(tall), wide.max(tall));
    let middle = between(low, high, 0.5);
    if points.len() == 4 && long > short * SWIPE_RATIO && short < SWIPE_TO {
        let inset = short * 0.36;
        let line = if wide > tall {
            [[low[0] + inset, middle[1]], [high[0] - inset, middle[1]]]
        } else {
            [[middle[0], low[1] + inset], [middle[0], high[1] - inset]]
        };
        stroke(&line, seed, short, marks);
        return;
    }
    if short < DROP_TO {
        marks.drop(bead(middle, short / 2.0, seed));
        return;
    }
    let rim = (short * 0.2).min(MAX_RIM);
    marks.film.push(skin(points, seed, -0.1, 0.17));
    marks.wet.push(skin(points, seed, 0.02, 0.17));
    // A hole in the pool: it runs the other way round.
    let inside = skin(points, seed.plus(20), rim, rim * 0.45);
    marks.wet.push(wound(inside, false));
    if short > SMEAR_FROM {
        smear(points, low[1], high[1], seed, marks);
    } else {
        marks.flesh.push(skin(points, seed.plus(4), rim * 0.6, 0.1));
    }
}

/// Back and forth across a large shape until it is nearly covered.
fn smear(points: &[GridPoint], top: f32, bottom: f32, seed: Seed, marks: &mut Marks) {
    let rows = ((bottom - top) / SMEAR_GAP).round().max(1.0) as usize;
    let mut swipes = Marks::default();
    for row in 0..rows {
        let y = top + (row as f32 + 0.5) * (bottom - top) / rows as f32;
        let mut cuts: Vec<f32> = points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .filter(|(a, b)| (a[1] <= y) != (b[1] <= y))
            .map(|(a, b)| a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]))
            .collect();
        cuts.sort_by(f32::total_cmp);
        for cut in cuts.as_chunks::<2>().0 {
            if cut[1] - cut[0] < MIN_SMEAR {
                continue;
            }
            let row_index = row as i32;
            let mut line = [
                [cut[0] + 1.0, y + 0.2 * seed.at(row_index + 50)],
                [cut[1] - 1.0, y + 0.3 * seed.at(row_index)],
            ];
            if row % 2 == 1 {
                line.reverse();
            }
            stroke(
                &line,
                seed.plus(11 * (row + 1)),
                SMEAR_GAP * 0.95,
                &mut swipes,
            );
        }
    }
    // The puddle under them is the film, and their pools drown in it.
    marks.flesh.append(&mut swipes.flesh);
}

/// A closed outline in dabs.
fn dashed(points: &[GridPoint], seed: Seed, marks: &mut Marks) {
    let mut ring = points.to_vec();
    ring.push(points[0]);
    let (ring, length) = resample(&ring);
    let count = ((length / DASH).round() as usize).max(MIN_STEPS);
    let last = ring.len() - 1;
    for dab in 0..count {
        let begin = dab * last / count;
        let stop = ((dab as f32 + DASH_SHARE) * last as f32 / count as f32) as usize;
        let line = &ring[begin..=stop.max(begin + 1)];
        stroke(line, seed.plus(13 * dab), STROKE * 0.95, marks);
    }
}

/// A run of blood that ends in a heavy bead.
fn drip([x, y]: GridPoint, length: f32, seed: Seed, marks: &mut Marks) {
    let steps = ((length / STEP) as usize).max(MIN_STEPS);
    let at = |i: usize| i as f32 / steps as f32;
    let line: Contour = (0..=steps)
        .map(|i| [x + 0.1 * seed.noise(i as f32 / 3.0), y + length * at(i)])
        .collect();
    let half: Vec<f32> = (0..=steps)
        .map(|i| 0.33 + 0.5 * swell(at(i) * length, 0.5) + 0.32 * ramp(0.5, 0.95, at(i)))
        .collect();
    marks.drop(ribbon(&line, &normals(&line), &half, &half));
}
