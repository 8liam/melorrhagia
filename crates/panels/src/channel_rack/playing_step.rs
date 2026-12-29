//! The mark on the step that plays. A view of its own, so that a step does not
//! paint the pads of every row again.

use gpui::{
    Bounds, Context, IntoElement, ParentElement as _, Render, ScrollHandle, Styled as _, Window,
    div, point, px, size,
};
use studio_core::PlayMode;
use studio_core::time::ticks_per_step;
use studio_state::{AppState, EngineEvent};
use studio_ui::blood::{Flow, Ink, Seed, blood_canvas, smear, splat};
use studio_ui::theme;

use super::config::*;

/// Lies over the rows and takes no mouse input.
pub(super) struct PlayingStep {
    /// `None` while stopped and in song mode, where the pattern's place in the
    /// song decides.
    step: Option<u32>,
    /// Sideways scroll position of the steps.
    scroll: ScrollHandle,
}

impl PlayingStep {
    pub(super) fn new(scroll: ScrollHandle, cx: &mut Context<Self>) -> Self {
        let engine = AppState::global(cx).engine.clone();
        cx.subscribe(&engine, |this, engine, event, cx| {
            if matches!(
                event,
                EngineEvent::PlayheadMoved | EngineEvent::TransportChanged
            ) {
                let step = playing(engine.read(cx).state());
                if this.step != step {
                    this.step = step;
                    cx.notify();
                }
            }
        })
        .detach();
        let step = playing(engine.read(cx).state());
        Self { step, scroll }
    }
}

fn playing(state: &studio_core::EngineState) -> Option<u32> {
    if !state.playing || state.mode != PlayMode::Pattern {
        return None;
    }
    u32::try_from(state.playhead.0 / ticks_per_step().0.max(1)).ok()
}

impl Render for PlayingStep {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme(cx);
        let (width, color) = (palette.sizes.step_width, palette.colors.playhead);
        let scroll = self.scroll.clone();
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(STEPS_LEFT))
            .right(px(STEPS_RIGHT))
            .overflow_hidden()
            .children(self.step.map(|step| {
                blood_canvas(move |bounds, window| {
                    let left = bounds.left()
                        + px(STEPS_PADDING)
                        + scroll.offset().x
                        + (width + px(STEP_GAP)) * step as f32;
                    let seed = Seed::of("rack-playing-step");
                    let column =
                        Bounds::new(point(left, bounds.top()), size(width, bounds.size.height));
                    let run = Ink::wet(color.opacity(PLAYING_ALPHA));
                    smear(column, Flow::Up, run, seed, window);
                    let drop = point(left + width / 2.0, bounds.top() + px(PLAYING_DROP_TOP));
                    splat(drop, px(PLAYING_DROP), Ink::wet(color), seed, window);
                })
            }))
    }
}
