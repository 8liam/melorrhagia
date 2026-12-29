use std::collections::HashSet;

use gpui::{Bounds, point, px, size};

use super::brush::draw;
use super::config::{BLEED, GRID};
use super::paint::{silhouette, svg};
use super::types::{FlIcon, GridPoint, Shape};

const SIZES: [f32; 4] = [12.0, 14.0, 16.0, 18.0];

fn points(shape: &Shape) -> Vec<GridPoint> {
    match *shape {
        Shape::Line(points) | Shape::Polygon(points, _) | Shape::Dashed(points) => points.to_vec(),
        Shape::Rect(min, max, _) => vec![min, max],
        Shape::Circle([x, y], r, _) | Shape::Arc([x, y], r, _, _) => {
            vec![[x - r, y - r], [x + r, y + r]]
        }
        Shape::Drip([x, y], length) => vec![[x, y], [x, y + length]],
    }
}

#[test]
fn all_lists_every_glyph_once() {
    let unique: HashSet<_> = FlIcon::ALL.iter().collect();
    assert_eq!(unique.len(), FlIcon::ALL.len());
}

#[test]
fn every_glyph_stays_on_the_grid() {
    for icon in FlIcon::ALL {
        assert!(!icon.shapes().is_empty(), "{icon:?} has no shapes");
        for shape in icon.shapes() {
            for [x, y] in points(shape) {
                assert!(
                    (0.0..=GRID).contains(&x) && (0.0..=GRID).contains(&y),
                    "{icon:?} leaves the grid at {x},{y}"
                );
            }
        }
    }
}

#[test]
fn every_glyph_builds_at_toolbar_sizes() {
    for icon in FlIcon::ALL {
        for side in SIZES {
            let bounds = Bounds::new(point(px(3.0), px(5.0)), size(px(side), px(side)));
            assert!(
                silhouette(icon, bounds).is_some(),
                "{icon:?} failed to build at {side}px"
            );
        }
    }
}

#[test]
fn every_mark_stays_near_the_grid() {
    // Strokes may run past an edge by a little, never into a neighbour.
    let allowed = -BLEED..=GRID + BLEED;
    for icon in FlIcon::ALL {
        let marks = draw(&format!("{icon:?}"), icon.shapes());
        for [x, y] in marks.layers().iter().flat_map(|(_, c)| c.iter().flatten()) {
            assert!(
                allowed.contains(x) && allowed.contains(y),
                "{icon:?} bleeds to {x},{y}"
            );
        }
    }
}

#[test]
fn a_glyph_is_drawn_the_same_every_time() {
    for icon in FlIcon::ALL {
        assert_eq!(svg(icon), svg(icon), "{icon:?}");
    }
}

#[test]
fn two_glyphs_never_share_a_hand() {
    let shapes = FlIcon::Play.shapes();
    let drawn = |name| format!("{:?}", draw(name, shapes));
    assert_ne!(drawn("Play"), drawn("Stop"));
}

#[test]
fn every_glyph_has_visible_extent() {
    // Strokes have width, so a straight line counts; a lone point does not.
    for icon in FlIcon::ALL {
        let all: Vec<GridPoint> = icon.shapes().iter().flat_map(points).collect();
        let span = |axis: usize| {
            let values = all.iter().map(|p| p[axis]);
            values.clone().fold(f32::MIN, f32::max) - values.fold(f32::MAX, f32::min)
        };
        assert!(
            span(0) > 0.0 || span(1) > 0.0,
            "{icon:?} draws no visible area"
        );
    }
}

#[test]
fn every_glyph_is_drawn_differently() {
    let mut seen = HashSet::new();
    for icon in FlIcon::ALL {
        assert!(
            seen.insert(format!("{:?}", icon.shapes())),
            "{icon:?} repeats another glyph's shapes"
        );
    }
}
