//! Output monitor: horizontal stereo peak bars for the master track.

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _, Window,
    px,
};
use studio_core::MixerTrackIndex;
use studio_state::{AppState, EngineEvent};
use studio_ui::TooltipExt as _;
use studio_ui::{Meter, Orientation};

use super::buttons::glassy;
use super::config::{MONITOR_BAR_LENGTH, MONITOR_HINT, MONITOR_WIDTH, ROW_HEIGHT};
use super::types::OutputMonitor;

impl OutputMonitor {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        let engine = AppState::global(cx).engine.clone();
        cx.subscribe(&engine, |_, _, event, cx| {
            if matches!(event, EngineEvent::MetersUpdated) {
                cx.notify();
            }
        })
        .detach();
        Self
    }
}

impl Render for OutputMonitor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let peak = AppState::global(cx).engine.read(cx).state().meters
            [usize::from(MixerTrackIndex::MASTER.0)];
        glassy("output-monitor", cx)
            .id("output-monitor")
            .w(px(MONITOR_WIDTH))
            .h(px(ROW_HEIGHT))
            .flex()
            .items_center()
            .justify_center()
            .child(
                Meter::new("output-monitor-peak", peak)
                    .orientation(Orientation::Horizontal)
                    .length(px(MONITOR_BAR_LENGTH)),
            )
            .tip(MONITOR_HINT)
    }
}
