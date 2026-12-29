//! Transport controls, the time panel and the CPU panel.

use std::collections::VecDeque;
use studio_ui::TooltipExt as _;

use gpui::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui::{
    App, Bounds, Context, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render,
    Role, StatefulInteractiveElement as _, Styled as _, Window, div, point, px, size,
};
use studio_core::{
    LinkAction, LinkTarget, PlayMode, Tick, TimeSignature, TransportControl, tick_to_bar_beat,
};
use studio_ui::ControlExt as _;

use crate::automation_menu::LINK_CONTROLLER;
use studio_state::{
    AppState, ChangeScope, EngineEvent, ProjectEvent,
    actions::{Panic, StopPlayback, TogglePlay, ToggleSongMode},
};
use studio_ui::blood::{BloodExt as _, Flow, Ink, Seed, blood_canvas, smear};
use studio_ui::{FlGlyph, FlIcon, Lcd, ToolButton, theme};

use crate::stain::{Stain, StainExt as _};

use super::buttons::{action_button, glassy, held, record_button};
use super::config::{
    BARS_LABEL, CPU_BAR_HEIGHT, CPU_GLYPH, CPU_GRAPH_HEIGHT, CPU_GROOVE_ALPHA, CPU_HINT,
    CPU_HISTORY, CPU_LINE_HEIGHT, CPU_PADDING, CPU_REFRESH, CPU_WIDTH, DOUBLE_CLICK, INNER_GAP,
    PATTERN_MODE_VALUE, PAUSE, PERCENT, PLAY, PLAY_MODE_GLYPH, PLAY_MODE_HINT, PLAY_MODE_WIDTH,
    POSITION_CHARS, ROW_HEIGHT, SECONDS_PER_MINUTE, SONG_MODE_VALUE, STOP, TIME_LABEL,
    TIME_LABEL_INSET, TIME_LABEL_TEXT, TIME_PANEL_HINT, TIME_PANEL_PADDING, TIME_PANEL_WIDTH,
    TIME_PRECISION, TRANSPORT_BUTTON_WIDTH, TRANSPORT_WIDTH, XRUN_HINT, XRUN_LABEL, XRUN_SHOWN_MAX,
};
use super::types::{Cpu, Position, TimeMode};

/// PAT / SONG switch, play and stop on one face.
pub(crate) fn transport(mode: PlayMode, playing: bool, cx: &App) -> impl IntoElement {
    held("transport", cx)
        .w(px(TRANSPORT_WIDTH))
        .h(px(ROW_HEIGHT))
        .flex()
        .items_center()
        .justify_between()
        .child(play_mode(mode, cx))
        .child(linkable(
            "play-link",
            TransportControl::Play,
            transport_cell(
                action_button(if playing { PAUSE } else { PLAY }, playing, TogglePlay).solid(),
            ),
        ))
        .child(linkable(
            "stop-link",
            TransportControl::Stop,
            transport_cell(stop_button()),
        ))
}

/// The record button with its link menu. It has a face of its own.
pub(crate) fn record_control(armed: bool, cx: &App) -> impl IntoElement {
    linkable(
        "record-link",
        TransportControl::Record,
        record_button(armed, cx),
    )
}

/// The part of the transport face around one button.
fn transport_cell(button: ToolButton) -> impl IntoElement {
    div()
        .w(px(TRANSPORT_BUTTON_WIDTH))
        .flex()
        .justify_center()
        .child(button)
}

/// A transport button whose right-click menu links it to a MIDI control.
fn linkable(
    id: &'static str,
    control: TransportControl,
    button: impl IntoElement,
) -> impl IntoElement {
    div().id(id).child(button).context_menu(move |menu, _, _| {
        menu.item(
            PopupMenuItem::new(LINK_CONTROLLER).on_click(move |_, window, cx| {
                let target = LinkTarget::Action(LinkAction::Transport(control));
                crate::link_dialog::open_link(target, window, cx);
            }),
        )
    })
}

/// Stop. A double-click also stops all sound, as FL's Stop does.
fn stop_button() -> ToolButton {
    let (id, icon, label) = STOP;
    ToolButton::new(id, icon, false)
        .tip(label.into())
        .shortcut(std::rc::Rc::new(StopPlayback))
        .on_click(|event, window, cx| {
            window.dispatch_action(Box::new(StopPlayback), cx);
            if event.click_count() >= DOUBLE_CLICK {
                window.dispatch_action(Box::new(Panic), cx);
            }
        })
}

/// Pill split in two with the pattern glyph on top and the song glyph below.
/// The active half is wet.
fn play_mode(mode: PlayMode, cx: &App) -> impl IntoElement {
    let colors = theme(cx).colors;
    let half = |icon: FlIcon, lit: bool| {
        let (cell, tint) = if lit {
            let seed = Seed::of(("play-mode", icon as u8));
            let ink = Ink::wet(colors.accent);
            let cell = div().relative().blood_pool(ink, seed);
            (cell, colors.accent_ink)
        } else {
            (div(), colors.text_muted)
        };
        cell.flex_1()
            .flex()
            .items_center()
            .justify_center()
            .child(FlGlyph::new(icon).size(px(PLAY_MODE_GLYPH)).color(tint))
    };
    div()
        .id("play-mode")
        .flex_shrink_0()
        .w(px(PLAY_MODE_WIDTH))
        .h(px(ROW_HEIGHT))
        .flex()
        .flex_col()
        .relative()
        .stained(Stain::Pool, Seed::of("play-mode"), &colors)
        .cursor_pointer()
        .control(Role::Button, cx)
        .aria_value(match mode {
            PlayMode::Pattern => PATTERN_MODE_VALUE,
            PlayMode::Song => SONG_MODE_VALUE,
        })
        .child(half(FlIcon::PatternMode, mode == PlayMode::Pattern))
        .child(half(FlIcon::SongMode, mode == PlayMode::Song))
        .action_tip(PLAY_MODE_HINT, Some(std::rc::Rc::new(ToggleSongMode)))
        .on_click(|_, window, cx| window.dispatch_action(Box::new(ToggleSongMode), cx))
}

impl Position {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        let app = AppState::global(cx);
        let engine = app.engine.clone();
        let project = app.project.clone();
        cx.subscribe(&engine, |_, _, event, cx| {
            if matches!(event, EngineEvent::PlayheadMoved) {
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(&project, |_, _, event, cx| {
            if matches!(
                event,
                ProjectEvent::Loaded | ProjectEvent::Changed(ChangeScope::Tempo | ChangeScope::All)
            ) {
                cx.notify();
            }
        })
        .detach();
        Self {
            mode: TimeMode::default(),
        }
    }
}

impl Render for Position {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = AppState::global(cx);
        let state = app.engine.read(cx).state();
        let colors = theme(cx).colors;
        let (text, label) = match self.mode {
            TimeMode::Bars => {
                let signature = app.project.read(cx).project().time_signature;
                (format_bar_beat_tick(state.playhead, signature), BARS_LABEL)
            }
            TimeMode::Time => (format_song_time(state.position_seconds), TIME_LABEL),
        };
        let seed = Seed::of("time-panel");
        glassy("time-panel", cx)
            .id("time-panel")
            .stained(Stain::Pool, seed, &colors)
            .w(px(TIME_PANEL_WIDTH))
            .h(px(ROW_HEIGHT))
            .pl(px(TIME_PANEL_PADDING))
            .flex()
            .items_center()
            .cursor_pointer()
            .control(Role::Button, cx)
            .aria_value(text.clone())
            .child(
                Lcd::new("song-position", text.into())
                    .min_chars(POSITION_CHARS)
                    .flush(),
            )
            .child(
                div()
                    .absolute()
                    .top(px(TIME_LABEL_INSET))
                    .right(px(TIME_LABEL_INSET))
                    .line_height(px(TIME_LABEL_TEXT))
                    .text_size(px(TIME_LABEL_TEXT))
                    .text_color(colors.text_muted)
                    .child(label),
            )
            .tip(TIME_PANEL_HINT)
            .on_click(cx.listener(|this, _, _, cx| {
                this.mode = this.mode.toggled();
                cx.notify();
            }))
    }
}

/// Formats `tick` as `bar:beat:tick` in the signature's beats, for example
/// `001:01:000`. Bars and beats count from one, ticks from zero.
pub(crate) fn format_bar_beat_tick(tick: Tick, signature: TimeSignature) -> String {
    let position = tick_to_bar_beat(tick, signature);
    format!(
        "{:03}:{:02}:{:03}",
        position.bar + 1,
        position.beat + 1,
        position.tick
    )
}

/// Formats song seconds as `minutes:seconds.hundredths`, for example
/// `1:05.25`. Negative or invalid values show as zero.
pub(crate) fn format_song_time(seconds: f64) -> String {
    let hundredths = if seconds.is_finite() && seconds > 0.0 {
        (seconds * TIME_PRECISION as f64).floor() as u64
    } else {
        0
    };
    let whole = hundredths / TIME_PRECISION;
    format!(
        "{}:{:02}.{:02}",
        whole / SECONDS_PER_MINUTE,
        whole % SECONDS_PER_MINUTE,
        hundredths % TIME_PRECISION
    )
}

impl Cpu {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        let engine = AppState::global(cx).engine.clone();
        cx.subscribe(&engine, |this, _, event, cx| {
            if matches!(
                event,
                EngineEvent::MetersUpdated
                    | EngineEvent::PlayheadMoved
                    | EngineEvent::TransportChanged
            ) && this.refresh.is_none()
            {
                this.refresh = Some(cx.spawn(async |this, cx| {
                    cx.background_executor().timer(CPU_REFRESH).await;
                    let _ = this.update(cx, |this, cx| {
                        this.refresh = None;
                        this.push(cpu_percent(cx));
                        cx.notify();
                    });
                }));
            }
        })
        .detach();
        let mut cpu = Self {
            history: VecDeque::with_capacity(CPU_HISTORY),
            refresh: None,
        };
        cpu.push(cpu_percent(cx));
        cpu
    }

    /// Adds a sample to the graph, dropping the oldest when full.
    pub(crate) fn push(&mut self, percent: u32) {
        if self.history.len() == CPU_HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(percent);
    }

    fn percent(&self) -> u32 {
        self.history.back().copied().unwrap_or_default()
    }
}

fn cpu_percent(cx: &App) -> u32 {
    let cpu = AppState::global(cx).engine.read(cx).state().cpu_load;
    (cpu * PERCENT).round() as u32
}

/// The underrun count beside the CPU load: nothing until there is one.
fn xrun_text(xruns: u32) -> Option<String> {
    match xruns {
        0 => None,
        1..=XRUN_SHOWN_MAX => Some(format!("{xruns} {XRUN_LABEL}")),
        _ => Some(format!("{XRUN_SHOWN_MAX}+ {XRUN_LABEL}")),
    }
}

/// Share of a full bar, clamped to one.
fn fill(percent: u32) -> f32 {
    (percent as f32 / PERCENT).min(1.0)
}

/// The load now as a smear along the top of `bounds`, and the loads before it
/// as runs that hang from there. Lengths are exact.
fn paint_load(
    bounds: Bounds<Pixels>,
    load: f32,
    history: &[f32],
    ink: Ink,
    seed: Seed,
    window: &mut Window,
) {
    let top = bounds.top() + px(CPU_BAR_HEIGHT);
    let column = bounds.size.width / CPU_HISTORY as f32;
    let old = ink.dried();
    for (index, &sample) in history.iter().enumerate() {
        let run = Bounds::new(
            point(bounds.left() + column * index as f32, top),
            size(column - px(INNER_GAP), px(CPU_GRAPH_HEIGHT * sample)),
        );
        smear(run, Flow::Up, old, seed.part(index as u64), window);
    }
    let bar = size(bounds.size.width * load, px(CPU_BAR_HEIGHT));
    smear(
        Bounds::new(bounds.origin, bar),
        Flow::Right,
        ink,
        seed,
        window,
    );
}

impl Render for Cpu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = theme(cx).colors;
        let percent = self.percent();
        let xruns = AppState::global(cx).engine.read(cx).xruns();
        let hint = if xruns == 0 {
            CPU_HINT.to_owned()
        } else {
            format!("{CPU_HINT}. {xruns} {XRUN_HINT}")
        };
        let ink = if percent > PERCENT as u32 {
            colors.meter_high
        } else {
            colors.meter_low
        };
        let load = fill(percent);
        let history: Vec<f32> = self.history.iter().map(|&sample| fill(sample)).collect();
        let groove = Ink::dry(colors.muted.opacity(CPU_GROOVE_ALPHA));
        glassy("cpu-panel", cx)
            .id("cpu-panel")
            .w(px(CPU_WIDTH))
            .h(px(ROW_HEIGHT))
            .px(px(CPU_PADDING))
            .py(px(INNER_GAP))
            .flex()
            .flex_col()
            .text_xs()
            .line_height(px(CPU_LINE_HEIGHT))
            .text_color(colors.text_muted)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(INNER_GAP))
                    .child(
                        FlGlyph::new(FlIcon::Cpu)
                            .size(px(CPU_GLYPH))
                            .color(colors.text_muted),
                    )
                    .child(format!("{percent}%"))
                    .children(
                        xrun_text(xruns)
                            .map(|text| div().ml_auto().text_color(colors.meter_high).child(text)),
                    ),
            )
            .child(
                div()
                    .relative()
                    .mt_auto()
                    .w_full()
                    .h(px(CPU_BAR_HEIGHT + CPU_GRAPH_HEIGHT))
                    .child(blood_canvas(move |bounds, window| {
                        let bar = size(bounds.size.width, px(CPU_BAR_HEIGHT));
                        let bar = Bounds::new(bounds.origin, bar);
                        let seed = Seed::of("cpu-panel");
                        smear(bar, Flow::Right, groove, seed, window);
                        paint_load(bounds, load, &history, Ink::wet(ink), seed, window);
                    })),
            )
            .tip(hint)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signature(numerator: u8, denominator: u8) -> TimeSignature {
        TimeSignature {
            numerator,
            denominator,
        }
    }

    #[test]
    fn bar_beat_tick_follows_the_signature() {
        let common = signature(4, 4);
        assert_eq!(format_bar_beat_tick(Tick(0), common), "001:01:000");
        assert_eq!(format_bar_beat_tick(Tick(95), common), "001:01:095");
        assert_eq!(format_bar_beat_tick(Tick(96), common), "001:02:000");
        assert_eq!(format_bar_beat_tick(Tick(384), common), "002:01:000");
        // An eighth-note beat is 48 ticks and a 6/8 bar is 288.
        let compound = signature(6, 8);
        assert_eq!(format_bar_beat_tick(Tick(48), compound), "001:02:000");
        assert_eq!(format_bar_beat_tick(Tick(288), compound), "002:01:000");
        assert_eq!(
            format_bar_beat_tick(Tick(383), signature(1, 1)),
            "001:01:383"
        );
    }

    #[test]
    fn time_panel_click_switches_between_bars_and_time() {
        assert_eq!(TimeMode::default(), TimeMode::Bars);
        assert_eq!(TimeMode::Bars.toggled(), TimeMode::Time);
        assert_eq!(TimeMode::Time.toggled(), TimeMode::Bars);
    }

    #[test]
    fn cpu_graph_keeps_the_newest_samples() {
        let mut cpu = Cpu {
            history: VecDeque::new(),
            refresh: None,
        };
        for percent in 0..CPU_HISTORY as u32 + 2 {
            cpu.push(percent);
        }
        assert_eq!(cpu.history.len(), CPU_HISTORY);
        assert_eq!(cpu.history.front(), Some(&2));
        assert_eq!(cpu.percent(), CPU_HISTORY as u32 + 1);
    }

    #[test]
    fn the_underrun_count_shows_once_there_is_one_and_stays_short() {
        assert_eq!(xrun_text(0), None);
        assert_eq!(xrun_text(3).as_deref(), Some("3 xr"));
        assert_eq!(xrun_text(99).as_deref(), Some("99 xr"));
        assert_eq!(xrun_text(4_000).as_deref(), Some("99+ xr"));
    }

    #[test]
    fn song_time_shows_minutes_seconds_and_hundredths() {
        assert_eq!(format_song_time(0.0), "0:00.00");
        assert_eq!(format_song_time(65.257), "1:05.25");
        assert_eq!(format_song_time(3600.0), "60:00.00");
        assert_eq!(format_song_time(-1.0), "0:00.00");
        assert_eq!(format_song_time(f64::NAN), "0:00.00");
    }
}
