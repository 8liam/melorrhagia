//! The marks for `div`s and other elements.

use gpui::{Bounds, IntoElement, ParentElement, Pixels, Styled as _, Window, canvas};

use super::fills::{backdrop, pool};
use super::marks::frame;
use super::seed::Seed;
use super::smear::smear;
use super::types::{Flow, Ink};
use crate::theme::theme;

/// A layer over the whole parent that paints with `paint`. It takes no mouse
/// input. Children added after it lie on top of it.
pub fn blood_canvas(paint: impl FnOnce(Bounds<Pixels>, &mut Window) + 'static) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint(bounds, window),
    )
    .absolute()
    .inset_0()
}

/// Marks behind the children of an element. Call these before `child`. The
/// element needs no background or border of its own.
pub trait BloodExt: ParentElement + Sized {
    /// A hand drawn box along the edge, in place of `border_1`.
    fn blood_frame(self, width: Pixels, ink: impl Into<Ink>, seed: Seed) -> Self {
        let ink = ink.into();
        self.child(blood_canvas(move |bounds, window| {
            frame(bounds, width, ink, seed, window);
        }))
    }

    /// A glossy puddle that fills the element.
    fn blood_pool(self, ink: impl Into<Ink>, seed: Seed) -> Self {
        let ink = ink.into();
        self.child(blood_canvas(move |bounds, window| {
            pool(bounds, ink, seed, window);
        }))
    }

    /// One smear over the element.
    fn blood_smear(self, flow: Flow, ink: impl Into<Ink>, seed: Seed) -> Self {
        let ink = ink.into();
        self.child(blood_canvas(move |bounds, window| {
            smear(bounds, flow, ink, seed, window);
        }))
    }

    /// Old stains over the element's own background.
    fn blood_backdrop(self, seed: Seed) -> Self {
        self.child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, cx| {
                    let colors = theme(cx).colors;
                    backdrop(bounds, &colors, seed, window);
                },
            )
            .absolute()
            .inset_0(),
        )
    }
}

impl<E: ParentElement> BloodExt for E {}
