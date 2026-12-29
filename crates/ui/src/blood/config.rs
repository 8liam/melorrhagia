//! Sizes, odds and colors of the marks. Lengths are logical pixels unless a
//! note says otherwise.

use studio_core::Rgb;

// Seeds: FNV-1a and SplitMix64.
pub(super) const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
pub(super) const FNV_PRIME: u64 = 0x0100_0000_01b3;
pub(super) const MIX_STEP: u64 = 0x9e37_79b9_7f4a_7c15;
pub(super) const MIX_A: u64 = 0xbf58_476d_1ce4_e5b9;
pub(super) const MIX_B: u64 = 0x94d0_49bb_1331_11eb;

// Color ramp. Hues are in degrees and may pass 360.
/// Hue of the thickest and the thinnest wet blood.
pub(super) const HUE_THICK: f32 = 354.0;
pub(super) const HUE_THIN: f32 = 365.0;
/// Hue of the lamp's reflection, and its saturation and lightness.
pub(super) const HUE_GLOSS: f32 = 368.0;
pub(super) const GLOSS: (f32, f32) = (1.0, 0.92);
/// How much of the reflection covers the blood under it.
pub(super) const GLOSS_COVER: f32 = 0.92;
/// Lightness of thick blood as a share of the ink, for inks up to the middle
/// lightness and for the palest. Pale blood is thin, so it varies less.
pub(super) const THICK_LIGHTNESS: (f32, f32) = (0.24, 0.72);
/// Lightness of thin blood as a share of the ink, and what near black gets on
/// top.
pub(super) const THIN_LIGHTNESS: (f32, f32) = (1.14, 0.03);
/// Lightness of the cracks and of the brightest plates of a dried film.
pub(super) const DRY_LIGHTNESS: (f32, f32) = (0.42, 1.30);
/// Hue of a mark that dried.
pub(super) const SHADE_LEAN: f32 = 370.0;
/// Saturation and lightness a wet ink keeps when it dries.
pub(super) const FLOW_DRIED: (f32, f32) = (0.55, 0.80);
/// Least saturation of a dried ink, so near black still dries brown.
pub(super) const DRIED_SATURATION: f32 = 0.18;

// Colored sheets.
/// Levels an ink is rounded to before it colors a sheet, so a color that fades
/// does not make a sheet for each frame.
pub(super) const INK_LEVELS: f32 = 63.0;
pub(super) const ALPHA_LEVELS: f32 = 15.0;
/// Memory the colored sheets may take. The ones not used longest go first.
pub(super) const MAX_BAKED_BYTES: usize = 96 * 1024 * 1024;
pub(super) const TONES: usize = 256;

// Smears.
/// Thinner marks are plain rectangles, since a wobble would be noise.
pub(super) const MIN_THICKNESS: f32 = 3.0;
pub(super) const MIN_LENGTH: f32 = 3.0;
/// Smears shorter than this many thicknesses are one touch of a finger.
pub(super) const DAB_RATIO: f32 = 4.3;

// Pools.
/// Pools with less room than this for a corner are plain rectangles.
pub(super) const MIN_POOL_CORNER: f32 = 2.5;

// Drawn lines.
/// A line is painted from a sprite this much thicker, since its wavering edge
/// stays inside the sprite.
pub(super) const STROKE_ROOM: f32 = 1.35;
/// Slopes under this many pixels count as level or upright.
pub(super) const STROKE_LEVEL: f32 = 0.75;
/// How far the lines of a frame miss its corners and its edge.
pub(super) const FRAME_OVERSHOOT: f32 = 2.5;
pub(super) const FRAME_JITTER: f32 = 0.6;
/// Boxes with a side under this get a plain outline.
pub(super) const MIN_FRAME: f32 = 10.0;

// Ribbons: lines that bend.
/// Distance between two points of a ribbon, and between two knots of its
/// changes in width as a share of the width.
pub(super) const RIBBON_STEP: f32 = 3.0;
pub(super) const RIBBON_KNOT: f32 = 5.0;
/// Thinnest and thickest part as a share of the width.
pub(super) const RIBBON_WIDTH: (f32, f32) = (0.72, 1.22);
/// Lengths of the pool at the start and the taper at the end, in widths.
pub(super) const RIBBON_POOL: f32 = 2.5;
pub(super) const RIBBON_TAPER: f32 = 7.0;
/// Extra width of the pool at the start.
pub(super) const RIBBON_SWELL: f32 = 0.45;
/// Width the taper ends at.
pub(super) const RIBBON_TIP: f32 = 0.25;
/// The lighter core of a wet ribbon: its width and how far it sits down and
/// right, as shares of the width.
pub(super) const CORE_WIDTH: f32 = 0.58;
pub(super) const CORE_SHIFT: f32 = 0.08;
/// Ribbons under this width have no core and no reflection.
pub(super) const MIN_CORE_WIDTH: f32 = 1.75;
/// The reflection on a wet ribbon: its width, how far it sits up and left, and
/// the noise above which it shows.
pub(super) const GLINT_WIDTH: f32 = 0.24;
pub(super) const GLINT_SHIFT: f32 = 0.20;
pub(super) const GLINT_ABOVE: f32 = 0.15;
/// Knots of the reflection, in widths.
pub(super) const GLINT_KNOT: f32 = 6.0;
/// Built ribbons kept between frames.
pub(super) const MAX_BUILT_RIBBONS: usize = 512;
/// How far a hand drawn ring goes past its start, in radians.
pub(super) const RING_OVERLAP: f32 = 0.35;

// Drips.
/// Room each drip has along its edge.
pub(super) const DRIP_ROOM: f32 = 22.0;
/// Width of a drip as a share of the drawn one.
pub(super) const DRIP_WIDTH: (f32, f32) = (0.9, 1.5);
/// Drips thinner than this are gone.
pub(super) const MIN_DRIP: f32 = 1.2;
/// Shortest and longest cycle of one drip in seconds.
pub(super) const DRIP_SECONDS: (f32, f32) = (7.0, 17.0);
/// Share of the cycle in which a drip runs. After that it thins out.
pub(super) const DRIP_RUNS: f32 = 0.78;
/// Shortest drip as a share of the room below the edge.
pub(super) const DRIP_REACH: f32 = 0.30;

// Fills.
/// Logical pixels per picture pixel of the stains behind a panel.
pub(super) const STAIN_SCALE: f32 = 2.0;
/// Strength of those stains on dark and on light surfaces.
pub(super) const STAIN_ALPHA: (f32, f32) = (0.55, 0.16);

// The clock.
/// Seconds one feed may move the clock, so a stall does not make drips jump.
pub(super) const MAX_FEED_SECONDS: f32 = 0.1;
/// How fast the shown level falls, in full scales per second.
pub(super) const LEVEL_FALL: f32 = 1.6;
/// How fast the beat pulse fades over one beat.
pub(super) const BEAT_FALL: f32 = 5.0;
/// Peak level from which the master clips.
pub const CLIPPING_LEVEL: f32 = 1.0;
/// Seconds between two spatters while the master clips.
pub(super) const SPATTER_SECONDS: f32 = 0.35;
/// Seconds a spatter stays, how many there are at once and in how many steps
/// they fade.
pub(super) const SPATTER_LIFE: f32 = 4.0;
pub(super) const MAX_SPATTERS: usize = 9;
pub(super) const SPATTER_FADES: f32 = 4.0;
pub(super) const SPATTER_ALPHA: f32 = 0.7;
/// Widths of a spatter, and where on the edge it lands as shares of the height:
/// below the toolbar and above the hint bar.
pub(super) const SPATTER_SIZE: (f32, f32) = (24.0, 58.0);
pub(super) const SPATTER_HEIGHTS: (f32, f32) = (0.18, 0.92);
/// How much of the beat and level each setting shows, and the speed of drips.
pub(super) const SEEP: (f32, f32) = (0.0, 0.45);
pub(super) const HEMORRHAGE: (f32, f32) = (1.0, 1.0);

/// Colors to offer where the user picks one. All of them are blood, and
/// `Theme::project_color` shows each as itself.
pub const BLOOD_SWATCHES: [(&str, Rgb); 8] = [
    ("Arterial", Rgb(0xd8_2a_1e)),
    ("Venous", Rgb(0x9e_14_20)),
    ("Fresh", Rgb(0xf0_5a_40)),
    ("Serum", Rgb(0xe8_b0_a4)),
    ("Wine", Rgb(0x7a_24_36)),
    ("Rust", Rgb(0x96_4a_36)),
    ("Dried", Rgb(0x6e_44_3e)),
    ("Clot", Rgb(0x48_20_24)),
];
