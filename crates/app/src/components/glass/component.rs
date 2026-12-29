//! Feeding the clock and painting the glass.

use std::time::Instant;

use gpui::{Context, IntoElement, Render, Styled as _, Window, canvas};
use studio_core::{EngineState, PPQ};
use studio_state::AppState;
use studio_ui::blood::{self, Vitals};

use super::types::Glass;

/// What the engine state means for the bleed clock.
pub(super) fn vitals(state: &EngineState) -> Vitals {
    let master = &state.meters[0];
    let beat = u64::from(PPQ);
    Vitals {
        playing: state.playing,
        level: master.left.max(master.right),
        beat: (state.playhead.0 % beat) as f32 / beat as f32,
    }
}

impl Glass {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        let engine = AppState::global(cx).engine.clone();
        Self {
            fed: Instant::now(),
            _engine: cx.observe(&engine, |this, engine, cx| {
                let vitals = vitals(engine.read(cx).state());
                let now = Instant::now();
                let seconds = now.duration_since(this.fed).as_secs_f32();
                this.fed = now;
                // The clock itself needs no frame. Widgets that move already
                // repaint while the song plays.
                if blood::feed(vitals, seconds, cx) {
                    cx.notify();
                }
            }),
        }
    }
}

impl Render for Glass {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            |bounds, (), window, cx| blood::spatter(bounds, window, cx),
        )
        .absolute()
        .inset_0()
    }
}
