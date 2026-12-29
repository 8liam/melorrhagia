//! Marks that several panels share: films behind groups, stains under the
//! pointer, beads for lights and the stain of an empty panel. They are made
//! with `studio_ui::blood`.

mod config;

use gpui::component::scroll::Scrollbar;
use gpui::{
    Along as _, Axis, Bounds, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
    transparent_black,
};
use studio_ui::ThemeColors;
use studio_ui::blood::{Flow, Ink, Seed, Shade, blood_canvas, pool, ring, smear, splat};

use config::*;

/// Shape of a stain under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stain {
    /// Dragged from left to right, for rows and wide cells.
    Smear,
    /// Filled to every edge, for buttons and square cells.
    Pool,
}

impl Stain {
    pub(crate) fn paint(self, bounds: Bounds<Pixels>, ink: Ink, seed: Seed, window: &mut Window) {
        match self {
            Self::Smear => smear(bounds, Flow::Right, ink, seed, window),
            Self::Pool => pool(bounds, ink, seed, window),
        }
    }
}

/// One of two strengths, for dark and for light themes.
fn on_theme((dark, light): (f32, f32), colors: &ThemeColors) -> f32 {
    if colors.panel.l > colors.text.l {
        light
    } else {
        dark
    }
}

/// The dried film that holds a group of controls.
pub(crate) fn film(colors: &ThemeColors) -> Ink {
    Ink::dry(colors.tool_face.opacity(on_theme(FILM_ALPHA, colors)))
}

/// A raised clot: buttons.
pub(crate) fn clot(colors: &ThemeColors) -> Ink {
    Shade::Clot.ink(colors)
}

/// Dark glass behind digits and meters.
pub(crate) fn glass(colors: &ThemeColors) -> Ink {
    Ink::wet(colors.lcd_face)
}

/// Wet blood under text: the selected row, tab or strip. Text in the theme's
/// text color reads on it.
pub(crate) fn selected(colors: &ThemeColors) -> Ink {
    soaked(colors, SELECTED_BLOOD)
}

fn soaked(colors: &ThemeColors, blood: (f32, f32)) -> Ink {
    let blood = colors.note.opacity(on_theme(blood, colors));
    Ink::wet(colors.active.blend(blood))
}

fn hovered(colors: &ThemeColors) -> Ink {
    Ink::dry(colors.hover.opacity(on_theme(HOVER_ALPHA, colors)))
}

/// Stains under the pointer. Call it before `child`, on an element that is
/// `relative`.
pub(crate) trait StainExt: ParentElement + InteractiveElement + Sized {
    /// A faint dried stain on hover and a wet one while the mouse is down.
    /// Neither costs anything while the pointer is elsewhere.
    fn stained(self, stain: Stain, seed: Seed, colors: &ThemeColors) -> Self {
        let (hover, pressed) = (hovered(colors), soaked(colors, PRESSED_BLOOD));
        self.group(GROUP).child(
            div()
                .absolute()
                .inset_0()
                .invisible()
                .group_hover(GROUP, |style| style.visible())
                .child(blood_canvas(move |bounds, window| {
                    stain.paint(bounds, hover, seed, window);
                }))
                .child(
                    // It notices the mouse only while it is painted, so it is
                    // transparent and not hidden.
                    div()
                        .id(PRESSED)
                        .absolute()
                        .inset_0()
                        .opacity(0.0)
                        .group_active(GROUP, |style| style.opacity(1.0))
                        .child(blood_canvas(move |bounds, window| {
                            stain.paint(bounds, pressed, seed, window);
                        })),
                ),
        )
    }
}

impl<E: ParentElement + InteractiveElement> StainExt for E {}

/// A small light. Wet blood when `lit`, a smaller dried spot when not.
pub(crate) fn bead(
    bounds: Bounds<Pixels>,
    lit: bool,
    color: Hsla,
    seed: Seed,
    window: &mut Window,
) {
    if lit {
        let across = bounds.size.width * BEAD_SPLAT;
        splat(bounds.center(), across, Ink::wet(color), seed, window);
    } else {
        let spot = Bounds::centered_at(bounds.center(), bounds.size * BEAD_DRIED);
        smear(spot, Flow::Right, Ink::dry(color), seed, window);
    }
}

/// The ring around a bead that marks it as solo or locked.
pub(crate) fn bead_ring(bounds: Bounds<Pixels>, ink: Ink, seed: Seed, window: &mut Window) {
    let radius = bounds.size.width / 2.0 + px(BEAD_RING_GAP);
    ring(bounds.center(), radius, px(BEAD_RING), ink, seed, window);
}

/// Where a list is scrolled to: a dried run over all of `track` with a clot on
/// it. It takes no mouse input and shows only while the list is longer than
/// its view. `flow` is [`Flow::Up`] for a list that scrolls up and down.
pub(crate) fn scroll_run(
    track: Bounds<Pixels>,
    flow: Flow,
    scroll: &ScrollHandle,
    colors: &ThemeColors,
    seed: Seed,
    window: &mut Window,
) {
    let axis = match flow {
        Flow::Up => Axis::Vertical,
        Flow::Right => Axis::Horizontal,
    };
    let view = scroll.bounds().size.along(axis);
    let hidden = scroll.max_offset().along(axis);
    if hidden <= px(0.0) || view <= px(0.0) {
        return;
    }
    let run = Ink::dry(colors.muted.opacity(RUN_ALPHA));
    smear(track, flow, run, seed.part(0), window);
    let whole = track.size.along(axis);
    let length = (whole * (view / (view + hidden)))
        .max(px(MIN_THUMB))
        .min(whole);
    let at = (-scroll.offset().along(axis) / hidden).clamp(0.0, 1.0);
    let thumb = Bounds::new(
        track
            .origin
            .apply_along(axis, |start| start + (whole - length) * at),
        track.size.apply_along(axis, |_| length),
    );
    pool(thumb, Ink::wet(colors.muted), seed.part(1), window);
}

/// Leaves the drawing of a scrollbar to [`scroll_run`], on a layer below the
/// bar. The bar keeps its mouse input and adds a sheen under the pointer.
pub(crate) fn clear_scrollbar(bar: Scrollbar, colors: &ThemeColors) -> Scrollbar {
    let sheen = colors.text.opacity(THUMB_SHEEN);
    bar.styles(move |styles| {
        styles
            .track(|track| track.bg(transparent_black()))
            .thumb(|thumb| thumb.bg(transparent_black()))
            .thumb_hover(move |thumb| thumb.bg(sheen))
            .thumb_active(move |thumb| thumb.bg(sheen))
    })
}

/// What a panel with nothing to show has in its middle: an old stain and a
/// line of text.
pub(crate) fn empty(
    text: impl Into<SharedString>,
    seed: Seed,
    colors: &ThemeColors,
) -> impl IntoElement + use<> {
    let ink = Ink::dry(colors.muted.opacity(on_theme(EMPTY_ALPHA, colors)));
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(EMPTY_GAP))
        .p(px(EMPTY_PADDING))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .size(px(EMPTY_STAIN))
                .child(blood_canvas(move |bounds, window| {
                    splat(bounds.center(), bounds.size.width, ink, seed, window);
                })),
        )
        .child(
            div()
                .text_center()
                .text_size(px(EMPTY_TEXT))
                .text_color(colors.text_muted)
                .child(text.into()),
        )
}
