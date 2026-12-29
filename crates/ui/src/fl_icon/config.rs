//! Glyph grid, brush and element defaults.

/// Glyph data is drawn on a square grid this many units wide.
pub(super) const GRID: f32 = 16.0;
/// How far strokes may run past the grid. Sprites are this much larger.
pub(super) const BLEED: f32 = 1.0;
/// Straight segments per full circle.
pub(super) const CIRCLE_SEGMENTS: f32 = 32.0;
/// Element size when the caller sets none.
pub(super) const DEFAULT_SIZE: f32 = 16.0;
/// Glyph placements whose built paths are kept between frames.
pub(super) const MAX_BUILT_GLYPHS: usize = 1024;
/// Prefix of the names glyphs have in the sprite atlas. No asset starts with it.
pub(super) const SPRITE_PREFIX: &str = "blood-glyph/";
/// A glyph painted as one path keeps one of this many points.
pub(super) const SILHOUETTE_STRIDE: usize = 2;
/// Decimals of the coordinates in a sprite's SVG.
pub(super) const SPRITE_DECIMALS: usize = 2;

// The brush, in grid units. `scripts/blood/build-icons.py` draws the component
// icons with the same one: change both together.

/// Opacity of blood spread thin.
pub(super) const FILM: f32 = 0.64;
/// Opacity of a normal stroke, laid over the film.
pub(super) const FLESH: f32 = 0.8;
/// Opacity of a pool.
pub(super) const WET: f32 = 1.0;
/// Width of a fingertip pressed normally.
pub(super) const STROKE: f32 = 1.75;
/// Distance between points along a stroke.
pub(super) const STEP: f32 = 0.55;
/// Fewest steps of a stroke, however short.
pub(super) const MIN_STEPS: usize = 4;
/// Times the corners of a line are rounded off.
pub(super) const SOFTEN_PASSES: usize = 2;
/// Straight runs longer than this bend.
pub(super) const BOW_FROM: f32 = 3.0;
/// Bend of a straight run as a share of its length.
pub(super) const BOW: f32 = 0.05;
/// Largest bend.
pub(super) const MAX_BOW: f32 = 0.5;
/// Pieces a bent run is drawn in.
pub(super) const BOW_PIECES: usize = 6;
/// A stroke shorter than this many widths is a fat dab.
pub(super) const FAT: f32 = 3.2;
/// How far a line wanders sideways.
pub(super) const DRIFT: f32 = 0.14;
/// Extra pressure where the finger lands, for a line and for a dab.
pub(super) const LANDING: (f32, f32) = (0.42, 0.08);
/// Extra pressure where the finger rests before it lifts.
pub(super) const RESTING: f32 = 0.36;
/// Pressure lost before a rest.
pub(super) const RESTING_TAIL: f32 = 0.12;
/// Pressure lost where the finger lifts, for a line and for a dab.
pub(super) const LIFTING: (f32, f32) = (0.42, 0.22);
/// Longest tail.
pub(super) const MAX_TAIL: f32 = 6.0;
/// Pressure that comes and goes along the way.
pub(super) const PRESSURE: f32 = 0.13;
/// Strokes shorter than this never run dry.
pub(super) const DRY_FROM: f32 = 2.4;
/// Share of a stroke the finger is loaded for, when it rests at the end and
/// when it does not.
pub(super) const LOADED: (f32, f32) = (0.62, 0.42);
/// Where the ridges of a fingertip sit across a stroke, their share of its half
/// width, and how far into the dry part they reach.
pub(super) const RIDGES: [[f32; 3]; 4] = [
    [-0.7, 0.3, 0.9],
    [-0.2, 0.15, 0.55],
    [0.24, 0.19, 0.7],
    [0.72, 0.28, 1.0],
];
/// Points around a bead.
pub(super) const BEAD_POINTS: usize = 10;
/// Closed outlines with more points than this go around in one stroke.
pub(super) const MAX_CORNERS: usize = 8;
/// Closed outlines shorter than this go around in one stroke.
pub(super) const TWO_STROKES_FROM: f32 = 12.0;
/// Widest stroke of a closed outline as a share of its shorter side.
pub(super) const OUTLINE_SHARE: f32 = 0.42;
/// Radius of a closing circle at its first and last point, as a share.
pub(super) const WINDING: (f32, f32) = (0.95, 1.08);
/// Points a circle runs past its start.
pub(super) const LAP: usize = 3;
/// Filled shapes narrower than this are one drop.
pub(super) const DROP_TO: f32 = 2.0;
/// Filled rectangles narrower than this are one swipe.
pub(super) const SWIPE_TO: f32 = 4.0;
/// Length of a swipe, at least, in widths.
pub(super) const SWIPE_RATIO: f32 = 1.6;
/// Filled shapes wider than this show the swipes that filled them.
pub(super) const SMEAR_FROM: f32 = 5.0;
/// Distance between those swipes.
pub(super) const SMEAR_GAP: f32 = 1.9;
/// Shortest of those swipes.
pub(super) const MIN_SMEAR: f32 = 2.4;
/// Thickest rim of a puddle.
pub(super) const MAX_RIM: f32 = 1.0;
/// Length of a dab and its gap in a dashed outline.
pub(super) const DASH: f32 = 3.6;
/// Share of that length the dab takes.
pub(super) const DASH_SHARE: f32 = 0.56;
