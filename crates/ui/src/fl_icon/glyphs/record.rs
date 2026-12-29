//! Recording panel glyphs.

use crate::fl_icon::types::{Ink, Shape};

pub(super) const METRONOME: &[Shape] = &[
    Shape::Polygon(
        &[[2.0, 14.0], [6.0, 2.0], [9.0, 2.0], [13.0, 14.0]],
        Ink::Stroke,
    ),
    Shape::Line(&[[7.0, 11.0], [13.0, 3.0]]),
    Shape::Line(&[[10.0, 5.0], [12.0, 6.5]]),
];

pub(super) const WAIT_FOR_INPUT: &[Shape] = &[
    Shape::Line(&[[3.0, 2.0], [13.0, 2.0]]),
    Shape::Line(&[[3.0, 14.0], [13.0, 14.0]]),
    Shape::Line(&[
        [4.0, 2.0],
        [4.27, 3.56],
        [5.01, 4.95],
        [6.07, 6.22],
        [7.34, 7.42],
        [8.66, 8.58],
        [9.93, 9.78],
        [10.99, 11.05],
        [11.73, 12.44],
        [12.0, 14.0],
    ]),
    Shape::Line(&[
        [12.0, 2.0],
        [11.73, 3.56],
        [10.99, 4.95],
        [9.93, 6.22],
        [8.66, 7.42],
        [7.34, 8.58],
        [6.07, 9.78],
        [5.01, 11.05],
        [4.27, 12.44],
        [4.0, 14.0],
    ]),
];

pub(super) const COUNT_IN: &[Shape] = &[
    Shape::Line(&[[6.0, 1.25], [10.0, 1.25]]),
    Shape::Line(&[[12.25, 4.75], [13.75, 3.25]]),
    Shape::Circle([8.0, 9.25], 5.25, Ink::Stroke),
    Shape::Line(&[[8.0, 9.75], [8.0, 6.25]]),
];

pub(super) const STEP_EDIT: &[Shape] = &[
    Shape::Rect([1.0, 2.5], [3.5, 8.5], Ink::Fill),
    Shape::Rect([6.75, 2.5], [9.25, 8.5], Ink::Fill),
    Shape::Rect([12.5, 2.5], [15.0, 8.5], Ink::Fill),
    // The cursor under the current step.
    Shape::Polygon(&[[8.0, 9.75], [11.0, 14.0], [5.0, 14.0]], Ink::Fill),
];

pub(super) const BLEND_RECORD: &[Shape] = &[
    Shape::Circle([6.0, 9.5], 4.25, Ink::Fill),
    Shape::Line(&[[12.5, 1.5], [12.5, 7.5]]),
    Shape::Line(&[[9.5, 4.5], [15.5, 4.5]]),
    Shape::Drip([4.5, 12.75], 2.75),
];

pub(super) const TYPING_KEYBOARD: &[Shape] = &[
    Shape::Polygon(
        &[[1.0, 2.5], [15.0, 2.5], [15.0, 13.5], [1.0, 13.5]],
        Ink::Stroke,
    ),
    Shape::Circle([4.0, 5.5], 0.8, Ink::Fill),
    Shape::Circle([6.7, 5.5], 0.8, Ink::Fill),
    Shape::Circle([9.4, 5.5], 0.8, Ink::Fill),
    Shape::Circle([12.1, 5.5], 0.8, Ink::Fill),
    Shape::Circle([5.3, 8.0], 0.8, Ink::Fill),
    Shape::Circle([8.0, 8.0], 0.8, Ink::Fill),
    Shape::Circle([10.7, 8.0], 0.8, Ink::Fill),
    Shape::Line(&[[5.0, 10.75], [11.0, 10.75]]),
];

pub(super) const AUTO_SCROLL: &[Shape] = &[
    Shape::Line(&[[2.0, 3.5], [2.0, 12.5]]),
    Shape::Line(&[[4.5, 8.0], [13.0, 8.0]]),
    Shape::Line(&[[10.0, 5.0], [13.0, 8.0], [10.0, 11.0]]),
];
