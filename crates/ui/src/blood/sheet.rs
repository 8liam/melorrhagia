//! Where each piece lies on the sprite sheets. Written by
//! `scripts/blood/build-sprites.py`, so change it there.

use super::types::{Cell, DripSheet, SmearSheet, SplatSheet};

/// Side of a tile that repeats, in picture pixels, without its border of 1.
pub(super) const TILE: f32 = 384.0;
/// Side of a pool in logical pixels.
pub(super) const POOL_SIDE: f32 = 72.0;
/// Side of a corner piece of a pool in logical pixels.
pub(super) const POOL_CORNER: f32 = 20.0;
/// Picture pixels per logical pixel of a pool.
pub(super) const POOL_SCALE: f32 = 2.0;
/// Pools side by side on their sheet, and the gap between two.
pub(super) const POOL_VARIANTS: u32 = 3;
pub(super) const POOL_GAP: f32 = 4.0;

/// Smears dragged to the right, thinnest first.
pub(super) const ACROSS: &[SmearSheet] = &[
    SmearSheet {
        sheet: Sheet::SmearH4,
        thickness: 4.0,
        start: &[
            Cell::new(0, 0, 9, 8),
            Cell::new(0, 12, 9, 8),
            Cell::new(0, 24, 9, 8),
            Cell::new(0, 36, 9, 8),
        ],
        short: &[
            Cell::new(9, 0, 10, 8),
            Cell::new(56, 0, 10, 8),
            Cell::new(9, 12, 10, 8),
            Cell::new(56, 12, 10, 8),
            Cell::new(9, 24, 10, 8),
            Cell::new(56, 24, 10, 8),
            Cell::new(9, 36, 10, 8),
            Cell::new(56, 36, 10, 8),
        ],
        long: &[
            Cell::new(19, 0, 37, 8),
            Cell::new(19, 12, 37, 8),
            Cell::new(19, 24, 37, 8),
            Cell::new(19, 36, 37, 8),
        ],
        end: &[
            Cell::new(66, 0, 15, 8),
            Cell::new(66, 12, 15, 8),
            Cell::new(66, 24, 15, 8),
            Cell::new(66, 36, 15, 8),
        ],
        dab: &[
            Cell::new(0, 48, 6, 8),
            Cell::new(10, 48, 8, 8),
            Cell::new(22, 48, 8, 8),
            Cell::new(34, 48, 11, 8),
            Cell::new(49, 48, 14, 8),
            Cell::new(67, 48, 19, 8),
            Cell::new(90, 48, 27, 8),
        ],
    },
    SmearSheet {
        sheet: Sheet::SmearH8,
        thickness: 8.0,
        start: &[
            Cell::new(0, 0, 18, 16),
            Cell::new(0, 20, 18, 16),
            Cell::new(0, 40, 18, 16),
            Cell::new(0, 60, 18, 16),
        ],
        short: &[
            Cell::new(18, 0, 21, 16),
            Cell::new(113, 0, 21, 16),
            Cell::new(18, 20, 21, 16),
            Cell::new(113, 20, 21, 16),
            Cell::new(18, 40, 21, 16),
            Cell::new(113, 40, 21, 16),
            Cell::new(18, 60, 21, 16),
            Cell::new(113, 60, 21, 16),
        ],
        long: &[
            Cell::new(39, 0, 74, 16),
            Cell::new(39, 20, 74, 16),
            Cell::new(39, 40, 74, 16),
            Cell::new(39, 60, 74, 16),
        ],
        end: &[
            Cell::new(134, 0, 30, 16),
            Cell::new(134, 20, 30, 16),
            Cell::new(134, 40, 30, 16),
            Cell::new(134, 60, 30, 16),
        ],
        dab: &[
            Cell::new(0, 80, 12, 16),
            Cell::new(16, 80, 16, 16),
            Cell::new(36, 80, 16, 16),
            Cell::new(56, 80, 22, 16),
            Cell::new(82, 80, 29, 16),
            Cell::new(115, 80, 38, 16),
            Cell::new(157, 80, 54, 16),
        ],
    },
    SmearSheet {
        sheet: Sheet::SmearH14,
        thickness: 14.0,
        start: &[
            Cell::new(0, 0, 31, 28),
            Cell::new(0, 32, 31, 28),
            Cell::new(0, 64, 31, 28),
            Cell::new(0, 96, 31, 28),
        ],
        short: &[
            Cell::new(31, 0, 36, 28),
            Cell::new(196, 0, 36, 28),
            Cell::new(31, 32, 36, 28),
            Cell::new(196, 32, 36, 28),
            Cell::new(31, 64, 36, 28),
            Cell::new(196, 64, 36, 28),
            Cell::new(31, 96, 36, 28),
            Cell::new(196, 96, 36, 28),
        ],
        long: &[
            Cell::new(67, 0, 129, 28),
            Cell::new(67, 32, 129, 28),
            Cell::new(67, 64, 129, 28),
            Cell::new(67, 96, 129, 28),
        ],
        end: &[
            Cell::new(232, 0, 53, 28),
            Cell::new(232, 32, 53, 28),
            Cell::new(232, 64, 53, 28),
            Cell::new(232, 96, 53, 28),
        ],
        dab: &[
            Cell::new(0, 128, 21, 28),
            Cell::new(25, 128, 28, 28),
            Cell::new(57, 128, 28, 28),
            Cell::new(89, 128, 38, 28),
            Cell::new(131, 128, 50, 28),
            Cell::new(185, 128, 67, 28),
            Cell::new(256, 128, 95, 28),
        ],
    },
    SmearSheet {
        sheet: Sheet::SmearH24,
        thickness: 24.0,
        start: &[
            Cell::new(0, 0, 53, 48),
            Cell::new(0, 52, 53, 48),
            Cell::new(0, 104, 53, 48),
            Cell::new(0, 156, 53, 48),
        ],
        short: &[
            Cell::new(53, 0, 62, 48),
            Cell::new(336, 0, 62, 48),
            Cell::new(53, 52, 62, 48),
            Cell::new(336, 52, 62, 48),
            Cell::new(53, 104, 62, 48),
            Cell::new(336, 104, 62, 48),
            Cell::new(53, 156, 62, 48),
            Cell::new(336, 156, 62, 48),
        ],
        long: &[
            Cell::new(115, 0, 221, 48),
            Cell::new(115, 52, 221, 48),
            Cell::new(115, 104, 221, 48),
            Cell::new(115, 156, 221, 48),
        ],
        end: &[
            Cell::new(398, 0, 91, 48),
            Cell::new(398, 52, 91, 48),
            Cell::new(398, 104, 91, 48),
            Cell::new(398, 156, 91, 48),
        ],
        dab: &[
            Cell::new(0, 208, 36, 48),
            Cell::new(40, 208, 48, 48),
            Cell::new(92, 208, 48, 48),
            Cell::new(144, 208, 65, 48),
            Cell::new(213, 208, 86, 48),
            Cell::new(303, 208, 115, 48),
            Cell::new(422, 208, 163, 48),
        ],
    },
    SmearSheet {
        sheet: Sheet::SmearH44,
        thickness: 44.0,
        start: &[
            Cell::new(0, 0, 73, 66),
            Cell::new(0, 70, 73, 66),
            Cell::new(0, 140, 73, 66),
        ],
        short: &[
            Cell::new(73, 0, 86, 66),
            Cell::new(463, 0, 86, 66),
            Cell::new(73, 70, 86, 66),
            Cell::new(463, 70, 86, 66),
            Cell::new(73, 140, 86, 66),
            Cell::new(463, 140, 86, 66),
        ],
        long: &[
            Cell::new(159, 0, 304, 66),
            Cell::new(159, 70, 304, 66),
            Cell::new(159, 140, 304, 66),
        ],
        end: &[
            Cell::new(549, 0, 125, 66),
            Cell::new(549, 70, 125, 66),
            Cell::new(549, 140, 125, 66),
        ],
        dab: &[
            Cell::new(0, 210, 50, 66),
            Cell::new(54, 210, 66, 66),
            Cell::new(124, 210, 66, 66),
            Cell::new(194, 210, 89, 66),
            Cell::new(287, 210, 119, 66),
            Cell::new(410, 210, 158, 66),
            Cell::new(572, 210, 224, 66),
        ],
    },
    SmearSheet {
        sheet: Sheet::SmearH88,
        thickness: 88.0,
        start: &[
            Cell::new(0, 0, 97, 88),
            Cell::new(0, 92, 97, 88),
            Cell::new(0, 184, 97, 88),
        ],
        short: &[
            Cell::new(97, 0, 114, 88),
            Cell::new(616, 0, 114, 88),
            Cell::new(97, 92, 114, 88),
            Cell::new(616, 92, 114, 88),
            Cell::new(97, 184, 114, 88),
            Cell::new(616, 184, 114, 88),
        ],
        long: &[
            Cell::new(211, 0, 405, 88),
            Cell::new(211, 92, 405, 88),
            Cell::new(211, 184, 405, 88),
        ],
        end: &[
            Cell::new(730, 0, 167, 88),
            Cell::new(730, 92, 167, 88),
            Cell::new(730, 184, 167, 88),
        ],
        dab: &[
            Cell::new(0, 276, 66, 88),
            Cell::new(70, 276, 88, 88),
            Cell::new(162, 276, 88, 88),
            Cell::new(254, 276, 119, 88),
            Cell::new(377, 276, 158, 88),
            Cell::new(539, 276, 211, 88),
            Cell::new(754, 276, 299, 88),
        ],
    },
];

/// Smears dragged upward, thinnest first.
pub(super) const UPRIGHT: &[SmearSheet] = &[
    SmearSheet {
        sheet: Sheet::SmearV4,
        thickness: 4.0,
        start: &[
            Cell::new(0, 112, 8, 9),
            Cell::new(12, 112, 8, 9),
            Cell::new(24, 112, 8, 9),
            Cell::new(36, 112, 8, 9),
        ],
        short: &[
            Cell::new(0, 102, 8, 10),
            Cell::new(0, 55, 8, 10),
            Cell::new(12, 102, 8, 10),
            Cell::new(12, 55, 8, 10),
            Cell::new(24, 102, 8, 10),
            Cell::new(24, 55, 8, 10),
            Cell::new(36, 102, 8, 10),
            Cell::new(36, 55, 8, 10),
        ],
        long: &[
            Cell::new(0, 65, 8, 37),
            Cell::new(12, 65, 8, 37),
            Cell::new(24, 65, 8, 37),
            Cell::new(36, 65, 8, 37),
        ],
        end: &[
            Cell::new(0, 40, 8, 15),
            Cell::new(12, 40, 8, 15),
            Cell::new(24, 40, 8, 15),
            Cell::new(36, 40, 8, 15),
        ],
        dab: &[
            Cell::new(48, 115, 8, 6),
            Cell::new(48, 103, 8, 8),
            Cell::new(48, 91, 8, 8),
            Cell::new(48, 76, 8, 11),
            Cell::new(48, 58, 8, 14),
            Cell::new(48, 35, 8, 19),
            Cell::new(48, 4, 8, 27),
        ],
    },
    SmearSheet {
        sheet: Sheet::SmearV8,
        thickness: 8.0,
        start: &[
            Cell::new(0, 197, 16, 18),
            Cell::new(20, 197, 16, 18),
            Cell::new(40, 197, 16, 18),
            Cell::new(60, 197, 16, 18),
        ],
        short: &[
            Cell::new(0, 176, 16, 21),
            Cell::new(0, 81, 16, 21),
            Cell::new(20, 176, 16, 21),
            Cell::new(20, 81, 16, 21),
            Cell::new(40, 176, 16, 21),
            Cell::new(40, 81, 16, 21),
            Cell::new(60, 176, 16, 21),
            Cell::new(60, 81, 16, 21),
        ],
        long: &[
            Cell::new(0, 102, 16, 74),
            Cell::new(20, 102, 16, 74),
            Cell::new(40, 102, 16, 74),
            Cell::new(60, 102, 16, 74),
        ],
        end: &[
            Cell::new(0, 51, 16, 30),
            Cell::new(20, 51, 16, 30),
            Cell::new(40, 51, 16, 30),
            Cell::new(60, 51, 16, 30),
        ],
        dab: &[
            Cell::new(80, 203, 16, 12),
            Cell::new(80, 183, 16, 16),
            Cell::new(80, 163, 16, 16),
            Cell::new(80, 137, 16, 22),
            Cell::new(80, 104, 16, 29),
            Cell::new(80, 62, 16, 38),
            Cell::new(80, 4, 16, 54),
        ],
    },
    SmearSheet {
        sheet: Sheet::SmearV14,
        thickness: 14.0,
        start: &[
            Cell::new(0, 324, 28, 31),
            Cell::new(32, 324, 28, 31),
            Cell::new(64, 324, 28, 31),
            Cell::new(96, 324, 28, 31),
        ],
        short: &[
            Cell::new(0, 288, 28, 36),
            Cell::new(0, 123, 28, 36),
            Cell::new(32, 288, 28, 36),
            Cell::new(32, 123, 28, 36),
            Cell::new(64, 288, 28, 36),
            Cell::new(64, 123, 28, 36),
            Cell::new(96, 288, 28, 36),
            Cell::new(96, 123, 28, 36),
        ],
        long: &[
            Cell::new(0, 159, 28, 129),
            Cell::new(32, 159, 28, 129),
            Cell::new(64, 159, 28, 129),
            Cell::new(96, 159, 28, 129),
        ],
        end: &[
            Cell::new(0, 70, 28, 53),
            Cell::new(32, 70, 28, 53),
            Cell::new(64, 70, 28, 53),
            Cell::new(96, 70, 28, 53),
        ],
        dab: &[
            Cell::new(128, 334, 28, 21),
            Cell::new(128, 302, 28, 28),
            Cell::new(128, 270, 28, 28),
            Cell::new(128, 228, 28, 38),
            Cell::new(128, 174, 28, 50),
            Cell::new(128, 103, 28, 67),
            Cell::new(128, 4, 28, 95),
        ],
    },
    SmearSheet {
        sheet: Sheet::SmearV24,
        thickness: 24.0,
        start: &[
            Cell::new(0, 536, 48, 53),
            Cell::new(52, 536, 48, 53),
            Cell::new(104, 536, 48, 53),
        ],
        short: &[
            Cell::new(0, 474, 48, 62),
            Cell::new(0, 191, 48, 62),
            Cell::new(52, 474, 48, 62),
            Cell::new(52, 191, 48, 62),
            Cell::new(104, 474, 48, 62),
            Cell::new(104, 191, 48, 62),
        ],
        long: &[
            Cell::new(0, 253, 48, 221),
            Cell::new(52, 253, 48, 221),
            Cell::new(104, 253, 48, 221),
        ],
        end: &[
            Cell::new(0, 100, 48, 91),
            Cell::new(52, 100, 48, 91),
            Cell::new(104, 100, 48, 91),
        ],
        dab: &[
            Cell::new(156, 553, 48, 36),
            Cell::new(156, 501, 48, 48),
            Cell::new(156, 449, 48, 48),
            Cell::new(156, 380, 48, 65),
            Cell::new(156, 290, 48, 86),
            Cell::new(156, 171, 48, 115),
            Cell::new(156, 4, 48, 163),
        ],
    },
];

/// Splats, smallest first.
pub(super) const SPLATS: &[SplatSheet] = &[
    SplatSheet {
        side: 20.0,
        cells: &[
            Cell::new(0, 0, 40, 40),
            Cell::new(44, 0, 40, 40),
            Cell::new(88, 0, 40, 40),
            Cell::new(132, 0, 40, 40),
            Cell::new(176, 0, 40, 40),
            Cell::new(220, 0, 40, 40),
        ],
    },
    SplatSheet {
        side: 44.0,
        cells: &[
            Cell::new(0, 44, 66, 66),
            Cell::new(70, 44, 66, 66),
            Cell::new(140, 44, 66, 66),
            Cell::new(210, 44, 66, 66),
            Cell::new(280, 44, 66, 66),
        ],
    },
    SplatSheet {
        side: 96.0,
        cells: &[
            Cell::new(0, 114, 120, 120),
            Cell::new(124, 114, 120, 120),
            Cell::new(248, 114, 120, 120),
            Cell::new(372, 114, 120, 120),
        ],
    },
    SplatSheet {
        side: 180.0,
        cells: &[Cell::new(0, 238, 180, 180), Cell::new(184, 238, 180, 180)],
    },
];

/// Drips, narrowest first.
pub(super) const DRIPS: &[DripSheet] = &[
    DripSheet {
        width: 5.0,
        foot: &[
            Cell::new(0, 0, 10, 14),
            Cell::new(14, 0, 10, 14),
            Cell::new(28, 0, 10, 14),
            Cell::new(42, 0, 10, 14),
        ],
        trail: &[
            Cell::new(0, 14, 10, 30),
            Cell::new(14, 14, 10, 30),
            Cell::new(28, 14, 10, 30),
            Cell::new(42, 14, 10, 30),
        ],
        head: &[
            Cell::new(0, 44, 10, 20),
            Cell::new(14, 44, 10, 20),
            Cell::new(28, 44, 10, 20),
            Cell::new(42, 44, 10, 20),
        ],
    },
    DripSheet {
        width: 9.0,
        foot: &[
            Cell::new(56, 0, 18, 25),
            Cell::new(78, 0, 18, 25),
            Cell::new(100, 0, 18, 25),
            Cell::new(122, 0, 18, 25),
        ],
        trail: &[
            Cell::new(56, 25, 18, 54),
            Cell::new(78, 25, 18, 54),
            Cell::new(100, 25, 18, 54),
            Cell::new(122, 25, 18, 54),
        ],
        head: &[
            Cell::new(56, 79, 18, 36),
            Cell::new(78, 79, 18, 36),
            Cell::new(100, 79, 18, 36),
            Cell::new(122, 79, 18, 36),
        ],
    },
];

/// The pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Sheet {
    /// `smear-h4.png`
    SmearH4,
    /// `smear-h8.png`
    SmearH8,
    /// `smear-h14.png`
    SmearH14,
    /// `smear-h24.png`
    SmearH24,
    /// `smear-h44.png`
    SmearH44,
    /// `smear-h88.png`
    SmearH88,
    /// `smear-v4.png`
    SmearV4,
    /// `smear-v8.png`
    SmearV8,
    /// `smear-v14.png`
    SmearV14,
    /// `smear-v24.png`
    SmearV24,
    /// `splat.png`
    Splat,
    /// `drip.png`
    Drip,
    /// `pool.png`
    Pool,
    /// `wet.png`
    Wet,
    /// `stain.png`
    Stain,
}

impl Sheet {
    #[cfg(test)]
    pub(super) const ALL: [Self; 15] = [
        Self::SmearH4,
        Self::SmearH8,
        Self::SmearH14,
        Self::SmearH24,
        Self::SmearH44,
        Self::SmearH88,
        Self::SmearV4,
        Self::SmearV8,
        Self::SmearV14,
        Self::SmearV24,
        Self::Splat,
        Self::Drip,
        Self::Pool,
        Self::Wet,
        Self::Stain,
    ];

    pub(super) const fn png(self) -> &'static [u8] {
        match self {
            Self::SmearH4 => include_bytes!("../../../../assets/blood/smear-h4.png"),
            Self::SmearH8 => include_bytes!("../../../../assets/blood/smear-h8.png"),
            Self::SmearH14 => include_bytes!("../../../../assets/blood/smear-h14.png"),
            Self::SmearH24 => include_bytes!("../../../../assets/blood/smear-h24.png"),
            Self::SmearH44 => include_bytes!("../../../../assets/blood/smear-h44.png"),
            Self::SmearH88 => include_bytes!("../../../../assets/blood/smear-h88.png"),
            Self::SmearV4 => include_bytes!("../../../../assets/blood/smear-v4.png"),
            Self::SmearV8 => include_bytes!("../../../../assets/blood/smear-v8.png"),
            Self::SmearV14 => include_bytes!("../../../../assets/blood/smear-v14.png"),
            Self::SmearV24 => include_bytes!("../../../../assets/blood/smear-v24.png"),
            Self::Splat => include_bytes!("../../../../assets/blood/splat.png"),
            Self::Drip => include_bytes!("../../../../assets/blood/drip.png"),
            Self::Pool => include_bytes!("../../../../assets/blood/pool.png"),
            Self::Wet => include_bytes!("../../../../assets/blood/wet.png"),
            Self::Stain => include_bytes!("../../../../assets/blood/stain.png"),
        }
    }
}
