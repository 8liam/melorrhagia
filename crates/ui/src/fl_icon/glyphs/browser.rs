//! Browser tree node and expander glyphs.

use crate::fl_icon::types::{Ink, Shape};

/// Page outline with a folded top-right corner.
const PAGE: Shape = Shape::Polygon(
    &[
        [3.5, 1.5],
        [9.5, 1.5],
        [12.5, 4.5],
        [12.5, 14.5],
        [3.5, 14.5],
    ],
    Ink::Stroke,
);
const PAGE_FOLD: Shape = Shape::Line(&[[9.5, 1.5], [9.5, 4.5], [12.5, 4.5]]);

pub(super) const TREE_COLLAPSED: &[Shape] = &[Shape::Polygon(
    &[[6.0, 4.0], [11.0, 8.0], [6.0, 12.0]],
    Ink::Fill,
)];

pub(super) const TREE_EXPANDED: &[Shape] = &[Shape::Polygon(
    &[[4.5, 6.0], [11.5, 6.0], [8.0, 10.5]],
    Ink::Fill,
)];

pub(super) const FOLDER_OPEN: &[Shape] = &[
    Shape::Line(&[
        [12.5, 7.5],
        [12.5, 5.0],
        [7.5, 5.0],
        [6.0, 3.5],
        [1.5, 3.5],
        [1.5, 13.0],
    ]),
    Shape::Polygon(
        &[[1.5, 13.0], [4.0, 7.5], [14.5, 7.5], [12.0, 13.0]],
        Ink::Stroke,
    ),
];

pub(super) const FILE: &[Shape] = &[PAGE, PAGE_FOLD];

pub(super) const PRESET: &[Shape] = &[PAGE, PAGE_FOLD, Shape::Circle([8.0, 9.75], 2.25, Ink::Fill)];

pub(super) const PROJECT_FILE: &[Shape] = &[
    PAGE,
    PAGE_FOLD,
    Shape::Line(&[[6.0, 7.75], [8.5, 7.75]]),
    Shape::Line(&[[7.5, 11.0], [10.0, 11.0]]),
];

pub(super) const FOLDER_PLUS: &[Shape] = &[
    Shape::Polygon(
        &[
            [1.0, 13.75],
            [1.0, 2.25],
            [5.5, 2.25],
            [7.0, 4.0],
            [15.0, 4.0],
            [15.0, 13.75],
        ],
        Ink::Stroke,
    ),
    Shape::Line(&[[9.5, 6.25], [9.5, 11.75]]),
    Shape::Line(&[[6.75, 9.0], [12.25, 9.0]]),
];
