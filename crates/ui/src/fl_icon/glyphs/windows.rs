//! Window shortcut glyphs.

use crate::fl_icon::types::{Ink, Shape};

pub(super) const PLAYLIST: &[Shape] = &[
    Shape::Polygon(
        &[[2.0, 2.0], [14.0, 2.0], [14.0, 13.0], [2.0, 13.0]],
        Ink::Stroke,
    ),
    Shape::Line(&[[5.0, 2.0], [5.0, 13.0]]),
    Shape::Line(&[[7.5, 5.5], [10.5, 5.5]]),
    Shape::Line(&[[9.0, 9.5], [12.0, 9.5]]),
];

pub(super) const CHANNEL_RACK: &[Shape] = &[
    Shape::Line(&[[1.5, 3.5], [6.0, 3.5]]),
    Shape::Circle([9.5, 3.5], 1.1, Ink::Fill),
    Shape::Circle([13.5, 3.5], 1.1, Ink::Fill),
    Shape::Line(&[[1.5, 8.0], [6.0, 8.0]]),
    Shape::Circle([9.5, 8.0], 1.1, Ink::Fill),
    Shape::Circle([13.5, 8.0], 1.1, Ink::Fill),
    Shape::Line(&[[1.5, 12.5], [6.0, 12.5]]),
    Shape::Circle([9.5, 12.5], 1.1, Ink::Fill),
    Shape::Circle([13.5, 12.5], 1.1, Ink::Fill),
];

pub(super) const PIANO_ROLL: &[Shape] = &[
    Shape::Polygon(
        &[[1.0, 2.75], [15.0, 2.75], [15.0, 13.25], [1.0, 13.25]],
        Ink::Stroke,
    ),
    Shape::Rect([4.25, 3.0], [6.75, 9.0], Ink::Fill),
    Shape::Line(&[[5.5, 8.0], [5.5, 13.0]]),
    Shape::Rect([9.25, 3.0], [11.75, 9.0], Ink::Fill),
    Shape::Line(&[[10.5, 8.0], [10.5, 13.0]]),
];

pub(super) const BROWSER: &[Shape] = &[
    // A file tree.
    Shape::Line(&[[3.0, 1.75], [3.0, 13.0], [6.75, 13.0]]),
    Shape::Line(&[[3.0, 7.75], [6.75, 7.75]]),
    Shape::Rect([6.0, 1.75], [13.5, 4.25], Ink::Fill),
    Shape::Rect([8.25, 6.5], [14.5, 9.0], Ink::Fill),
    Shape::Rect([8.25, 11.75], [14.5, 14.25], Ink::Fill),
];

pub(super) const MIXER: &[Shape] = &[
    Shape::Line(&[[3.0, 1.75], [3.0, 14.25]]),
    Shape::Line(&[[8.0, 1.75], [8.0, 14.25]]),
    Shape::Line(&[[13.0, 1.75], [13.0, 14.25]]),
    Shape::Rect([0.9, 8.75], [5.1, 11.25], Ink::Fill),
    Shape::Rect([5.9, 4.0], [10.1, 6.5], Ink::Fill),
    Shape::Rect([10.9, 9.5], [15.1, 12.0], Ink::Fill),
];

pub(super) const PLUGIN_PICKER: &[Shape] = &[
    Shape::Line(&[[5.0, 2.0], [5.0, 6.0]]),
    Shape::Line(&[[11.0, 2.0], [11.0, 6.0]]),
    Shape::Polygon(
        &[
            [3.0, 6.0],
            [13.0, 6.0],
            [13.0, 7.0],
            [12.83, 8.29],
            [12.33, 9.5],
            [11.54, 10.54],
            [10.5, 11.33],
            [9.29, 11.83],
            [8.0, 12.0],
            [6.71, 11.83],
            [5.5, 11.33],
            [4.46, 10.54],
            [3.67, 9.5],
            [3.17, 8.29],
            [3.0, 7.0],
        ],
        Ink::Stroke,
    ),
    Shape::Line(&[[8.0, 12.0], [8.0, 15.0]]),
];

pub(super) const PERFORMANCE: &[Shape] = &[
    Shape::Rect([2.0, 2.0], [7.0, 7.0], Ink::Fill),
    Shape::Rect([9.0, 2.0], [14.0, 7.0], Ink::Stroke),
    Shape::Rect([2.0, 9.0], [7.0, 14.0], Ink::Stroke),
    Shape::Rect([9.0, 9.0], [14.0, 14.0], Ink::Stroke),
];
