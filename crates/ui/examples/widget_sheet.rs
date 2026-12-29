//! Draws every shared widget in every state and all four themes to PNG files,
//! without opening a window:
//!
//! `cargo run -p studio-ui --example widget_sheet -- <folder> [1|2] [theme]`
//!
//! The scale of the display is 2 when left out, and without a theme all four are
//! drawn. Each file is the page at rest with the interactive widgets below it: resting, hovered,
//! pressed and focused from the keyboard, one column each.

use std::error::Error;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AnyElement, AnyWindowHandle, AppContext as _, Context, Div, Entity, HeadlessAppContext,
    IntoElement, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement as _,
    Pixels, PlatformInput, PlatformTextSystem, Point, Render, Styled as _, Window,
    div, platform, point, px, size,
};
use image::{RgbaImage, imageops};
use studio_core::{
    MinMax, PanelGeometry, PanelKind, PeakLevel, StereoPeak, ThemeChoice, WaveformPeaks,
};
use studio_ui::*;

const WIDTH: f32 = 1000.0;
const PAGE_HEIGHT: f32 = 640.0;
/// Columns and rows of the interactive widgets.
const STATE_WIDTH: f32 = 125.0;
const STATE_HEIGHT: f32 = 64.0;
const STATES: [&str; 4] = ["rest", "hovered", "pressed", "focused"];
const LABEL: f32 = 10.0;
/// Longer than a tooltip waits and fades in.
const TOOLTIP_WAIT: Duration = Duration::from_secs(1);

type Failure = Box<dyn Error>;

fn wave(at: f32) -> f32 {
    let envelope = (1.0 - at).powf(1.6) * (0.55 + 0.45 * (at * 21.0).sin().abs());
    envelope * (0.7 + 0.3 * (at * 311.0).sin())
}

fn peaks(channels: u16) -> Arc<WaveformPeaks> {
    const BINS: usize = 4_000;
    let bins = (0..BINS)
        .map(|bin| {
            let level = wave(bin as f32 / BINS as f32);
            let side = |share: f32| MinMax {
                min: -level * share,
                max: level * (0.6 + 0.4 * share),
            };
            [side(1.0), side(0.7)]
        })
        .collect();
    Arc::new(WaveformPeaks {
        frames: BINS * 16,
        channels,
        levels: vec![PeakLevel {
            frames_per_bin: 16,
            bins,
        }],
    })
}

fn stereo(left: f32, right: f32) -> StereoPeak {
    StereoPeak { left, right }
}

fn group(name: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .child(div().text_size(px(LABEL)).child(name))
}

fn row(items: impl IntoIterator<Item = AnyElement>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .children(items)
}

fn line() -> Div {
    div().flex().items_start().gap(px(22.0))
}

struct Page {
    panel: Entity<FloatingPanel>,
}

struct Body;

impl Render for Body {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .p(px(8.0))
            .text_size(px(12.0))
            .child("Text on the panel reads on every stain.")
    }
}

impl Page {
    fn new(cx: &mut Context<Self>) -> Self {
        let body = cx.new(|_| Body);
        let geometry = PanelGeometry {
            kind: PanelKind::Mixer,
            x: 710.0,
            y: 470.0,
            width: 270.0,
            height: 150.0,
            visible: true,
        };
        let panel =
            cx.new(|cx| FloatingPanel::new("Mixer - Master".into(), body.into(), geometry, cx));
        panel.update(cx, |panel, cx| panel.set_menu_handler(|_, _, _| {}, cx));
        Self { panel }
    }
}

fn knobs() -> Div {
    let values = [0.0, 0.25, 0.5, 0.75, 1.0];
    let sizes = [KnobSize::Compact, KnobSize::Small, KnobSize::Large];
    group("knob").children(sizes.into_iter().enumerate().map(|(index, size)| {
        let plain = values.into_iter().enumerate().map(move |(at, value)| {
            Knob::new(("knob", index * 10 + at), value)
                .size(size)
                .into_any_element()
        });
        let bipolar = [0.2, 0.5, 0.8].into_iter().enumerate();
        let bipolar = bipolar.map(move |(at, value)| {
            Knob::new(("pan", index * 10 + at), value)
                .size(size)
                .bipolar(true)
                .into_any_element()
        });
        row(plain.chain(bipolar))
    }))
}

fn faders() -> Div {
    let values = [(0.0, false), (0.45, false), (0.8, false), (1.0, false), (0.8, true)];
    group("fader").child(row(values.into_iter().enumerate().map(
        |(index, (value, selected))| {
            Fader::new(("fader", index), value)
                .selected(selected)
                .into_any_element()
        },
    )))
}

fn meters() -> Div {
    let levels = [0.0, 0.05, 0.3, 0.7, 1.2];
    let plain = levels.into_iter().enumerate().map(|(index, level)| {
        Meter::new(("meter", index), stereo(level, level * 0.6)).into_any_element()
    });
    let rms = Meter::new("rms", stereo(0.8, 0.5)).rms(stereo(0.2, 0.1));
    let clips = [false, true].map(|clipped| {
        ClipIndicator::new(("clip", usize::from(clipped)), clipped).into_any_element()
    });
    let across = [0.1, 0.9].into_iter().enumerate().map(|(index, level)| {
        Meter::new(("across", index), stereo(level, level * 0.7))
            .orientation(Orientation::Horizontal)
            .length(px(110.0))
            .into_any_element()
    });
    group("meter, rms, clip lights")
        .child(row(plain.chain([rms.into_any_element()]).chain(clips)))
        .children(across)
}

fn bars() -> Div {
    let bar = |value: f32, origin: BarOrigin, tone: BarTone| {
        LevelBar::new(value)
            .origin(origin)
            .tone(tone)
            .orientation(Orientation::Horizontal)
    };
    let upright = [
        (0.6, BarOrigin::Start, BarTone::Accent),
        (0.4, BarOrigin::End, BarTone::Reduction),
        (-0.5, BarOrigin::Centre, BarTone::Level),
    ];
    group("level bar")
        .child(bar(0.0, BarOrigin::Start, BarTone::Accent))
        .child(bar(0.62, BarOrigin::Start, BarTone::Accent))
        .child(bar(0.62, BarOrigin::Start, BarTone::Level).thickness(px(5.0)))
        .child(bar(0.3, BarOrigin::End, BarTone::Reduction).thickness(px(14.0)))
        .child(bar(0.5, BarOrigin::Centre, BarTone::Accent))
        .child(row(upright.map(|(value, origin, tone)| {
            LevelBar::new(value)
                .origin(origin)
                .tone(tone)
                .length(px(60.0))
                .into_any_element()
        })))
}

fn steps() -> Div {
    let pads = |row_index: usize, lit: fn(usize) -> bool, accent: bool| {
        div()
            .flex()
            .gap(px(3.0))
            .children((0..16).map(move |index| {
                StepButton::new(("step", row_index * 16 + index), lit(index), index as u32)
                    .accent(accent)
            }))
    };
    let strip = (0..16)
        .map(|index| StripStep {
            level: 0.2 + 0.75 * ((index * 7) % 11) as f32 / 11.0,
            on: index % 3 != 1,
            accent: index % 5 == 0,
            slide: index % 6 == 2,
            active: index < 13,
        })
        .collect();
    group("steps: off, on, accented; strip")
        .child(pads(0, |_| false, false))
        .child(pads(1, |index| index % 3 == 0, false))
        .child(pads(2, |index| index % 4 < 2, true))
        .child(StepStrip::new(strip).width(px(270.0)))
}

fn keys() -> Div {
    group("keys")
        .child(
            KeyStrip::new(36, 84)
                .zones(vec![[48, 64]])
                .marks(vec![52, 61])
                .width(px(290.0)),
        )
        .child(
            KeyStrip::new(48, 60)
                .zones(vec![[50, 54]])
                .marks(vec![48, 51])
                .width(px(290.0))
                .height(px(60.0)),
        )
}

fn waves() -> Div {
    let overview: Arc<[f32]> = (0..140).map(|at| wave(at as f32 / 140.0)).collect();
    let bed = |peaks, id: &'static str, height| {
        div()
            .w(px(290.0))
            .h(px(height))
            .child(Waveform::new(id, peaks))
    };
    group("waveform, sample view")
        .child(bed(peaks(1), "mono", 40.0))
        .child(bed(peaks(2), "stereo", 60.0))
        .child(
            SampleView::new(overview)
                .span(0.12, 0.8)
                .looped(true)
                .region(Some([0.3, 0.5]))
                .markers(vec![0.3, 0.5, 0.66])
                .width(px(290.0)),
        )
}

fn curves() -> Div {
    let bell = |at: f32| 0.15 + 0.7 * (-(at - 0.4).powi(2) * 30.0).exp() * (1.0 - 0.3 * at);
    let points = |shape: &dyn Fn(f32) -> f32| -> Vec<[f32; 2]> {
        (0..=60)
            .map(|step| step as f32 / 60.0)
            .map(|at| [at, shape(at)])
            .collect()
    };
    let taps = (0..9)
        .flat_map(|tap| {
            let x = 0.06 + tap as f32 * 0.11;
            [[x, 0.0], [x, 0.9 * 0.8_f32.powi(tap)]]
        })
        .collect();
    let envelope = vec![[0.0, 0.0], [0.15, 0.95], [0.4, 0.55], [0.8, 0.5], [1.0, 0.0]];
    let sine = |at: f32| 0.5 + 0.42 * (at * std::f32::consts::TAU).sin();
    let width = px(200.0);
    group("curves")
        .child(row([
            CurveView::new(points(&bell))
                .backdrop(points(&|at| 0.1 + 0.4 * wave(at)))
                .marker(Some([0.4, bell(0.4)]))
                .width(width)
                .into_any_element(),
            CurveView::new(envelope.clone())
                .handles("envelope", envelope)
                .playhead(Some(0.3))
                .width(width)
                .into_any_element(),
        ]))
        .child(row([
            CurveView::new(taps)
                .stroke(CurveStroke::Segments)
                .width(width)
                .into_any_element(),
            CurveView::new(points(&sine))
                .bipolar()
                .width(width)
                .into_any_element(),
        ]))
}

fn displays() -> Div {
    group("lcd").child(row([
        Lcd::new("tempo", "102.500".into()).into_any_element(),
        Lcd::new("pattern", "Riser".into())
            .style(LcdStyle::Pale)
            .into_any_element(),
        Lcd::new("compact", "32".into())
            .size(LcdSize::Compact)
            .into_any_element(),
        Lcd::new("flush", "4".into()).flush().into_any_element(),
    ]))
}

fn tools() -> Div {
    let tool = |id: usize, active: bool| {
        ToolButton::new(("tool", id), FlIcon::Metronome, active)
            .tip("Metronome".into())
            .on_click(|_, _, _| {})
    };
    let icon = |id: usize, active: bool| tool(id, active).style(ToolStyle::Flat);
    group("tool buttons: off, active, solid, disabled")
        .child(row([
            tool(0, false).into_any_element(),
            tool(1, true).into_any_element(),
            tool(2, true).solid().into_any_element(),
            tool(3, false).disabled(true).into_any_element(),
            tool(4, true).disabled(true).into_any_element(),
            tool(5, true).labeled(true).into_any_element(),
        ]))
        .child(row([
            icon(6, false).into_any_element(),
            icon(7, true).into_any_element(),
            icon(8, true).solid().into_any_element(),
            icon(9, false).disabled(true).into_any_element(),
        ]))
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = theme(cx).colors;
        div()
            .size_full()
            .relative()
            .bg(colors.panel)
            .text_color(colors.text)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                line()
                    .child(knobs())
                    .child(faders())
                    .child(meters())
                    .child(bars()),
            )
            .child(line().child(steps()).child(keys()).child(waves()))
            .child(line().child(curves()))
            .child(line().child(displays()).child(tools()))
            .child(self.panel.clone())
    }
}

/// One of each interactive widget, in tab order.
fn interactive() -> Vec<AnyElement> {
    let tool = |id: usize, active: bool| {
        ToolButton::new(("tool", id), FlIcon::Metronome, active)
            .tip("Metronome".into())
            .on_click(|_, _, _| {})
    };
    vec![
        Knob::new("knob", 0.65)
            .size(KnobSize::Large)
            .into_any_element(),
        Knob::new("small", 0.65).into_any_element(),
        Fader::new("fader", 0.55)
            .height(px(56.0))
            .into_any_element(),
        StepButton::new("off", false, 0)
            .on_toggle(|_, _, _| {})
            .into_any_element(),
        StepButton::new("on", true, 0)
            .on_toggle(|_, _, _| {})
            .into_any_element(),
        Lcd::new("tempo", "102.500".into())
            .on_step(|_, _, _| {})
            .into_any_element(),
        tool(0, false).into_any_element(),
        tool(1, true).into_any_element(),
    ]
}

struct States;

impl Render for States {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = theme(cx).colors;
        div()
            .size_full()
            .bg(colors.panel_header)
            .text_color(colors.text)
            .flex()
            .children(interactive().into_iter().map(|widget| {
                div()
                    .w(px(STATE_WIDTH))
                    .h(px(STATE_HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(widget)
            }))
    }
}

/// The macOS platform only starts on the main thread and a window server, so
/// its text system is built directly.
fn text_system() -> Arc<dyn PlatformTextSystem> {
    #[cfg(target_os = "macos")]
    return Arc::new(gpui_apple::AppleTextSystem::new());
    #[cfg(not(target_os = "macos"))]
    return platform::current_platform(true).text_system();
}

/// The middle of state cell `index`.
fn cell(index: usize) -> Point<Pixels> {
    point(
        px(STATE_WIDTH * (index as f32 + 0.5)),
        px(STATE_HEIGHT / 2.0),
    )
}

fn send(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    input: impl Into<PlatformInput>,
) -> Result<(), Failure> {
    let input = input.into();
    cx.update_window(window, |_, window, cx| {
        window.dispatch_event(input, cx);
    })?;
    cx.run_until_parked();
    Ok(())
}

fn at(position: Point<Pixels>) -> PlatformInput {
    PlatformInput::MouseMove(MouseMoveEvent {
        position,
        pressed_button: None,
        modifiers: Default::default(),
    })
}

/// A new window with every interactive widget, widget `index` of it in `state`.
fn state_picture(
    cx: &mut HeadlessAppContext,
    scale: f32,
    index: usize,
    state: &str,
) -> Result<RgbaImage, Failure> {
    let columns = interactive().len() as f32;
    let window = cx.open_window(
        size(px(STATE_WIDTH * columns), px(STATE_HEIGHT)),
        |_, cx| cx.new(|_| States),
    )?;
    let window: AnyWindowHandle = window.into();
    cx.simulate_window_scale_factor_change(window, scale);
    cx.run_until_parked();
    match state {
        "hovered" => send(cx, window, at(cell(index)))?,
        "pressed" => {
            send(cx, window, at(cell(index)))?;
            let press = MouseDownEvent {
                button: MouseButton::Left,
                position: cell(index),
                modifiers: Default::default(),
                click_count: 1,
                first_mouse: false,
            };
            send(cx, window, PlatformInput::MouseDown(press))?;
        }
        "focused" => {
            cx.update_window(window, |_, window, cx| {
                // Only a key makes the focus visible.
                window.dispatch_keystroke(Keystroke::parse("shift").unwrap_or_default(), cx);
                for _ in 0..=index {
                    window.focus_next(cx);
                }
            })?;
            cx.run_until_parked();
        }
        _ => {}
    }
    Ok(cx.capture_screenshot(window)?)
}

struct Hovered;

impl Render for Hovered {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = theme(cx).colors;
        div().size_full().bg(colors.panel).p(px(8.0)).child(
            ToolButton::new("tool", FlIcon::Metronome, false).tip("Metronome, on the beat".into()),
        )
    }
}

fn tooltip(cx: &mut HeadlessAppContext, scale: f32) -> Result<RgbaImage, Failure> {
    let window = cx.open_window(size(px(220.0), px(90.0)), |window, cx| {
        let content = cx.new(|_| Hovered);
        let host = TooltipHost::mount(content, window, cx);
        cx.new(|cx| gpui::base::Root::new(host, window, cx))
    })?;
    let window: AnyWindowHandle = window.into();
    cx.simulate_window_scale_factor_change(window, scale);
    cx.run_until_parked();
    send(cx, window, at(point(px(20.0), px(20.0))))?;
    for _ in 0..2 {
        cx.advance_clock(TOOLTIP_WAIT);
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.refresh();
            window.simulate_next_frame(cx);
        })?;
        cx.run_until_parked();
    }
    Ok(cx.capture_screenshot(window)?)
}

fn draw(cx: &mut HeadlessAppContext, scale: f32, out: &Path) -> Result<(), Failure> {
    let window = cx.open_window(size(px(WIDTH), px(PAGE_HEIGHT)), |_, cx| cx.new(Page::new))?;
    cx.simulate_window_scale_factor_change(window.into(), scale);
    cx.run_until_parked();
    let page = cx.capture_screenshot(window.into())?;
    let pixels = |length: f32| (length * scale) as u32;
    let mut sheet = RgbaImage::new(
        page.width(),
        page.height() + pixels(STATE_HEIGHT) * STATES.len() as u32,
    );
    imageops::replace(&mut sheet, &page, 0, 0);
    for (row, state) in STATES.into_iter().enumerate() {
        for index in 0..interactive().len() {
            let picture = state_picture(cx, scale, index, state)?;
            let x = pixels(STATE_WIDTH * index as f32);
            let part = imageops::crop_imm(
                &picture,
                x,
                0,
                pixels(STATE_WIDTH),
                pixels(STATE_HEIGHT),
            );
            let y = page.height() + pixels(STATE_HEIGHT) * row as u32;
            imageops::replace(&mut sheet, &part.to_image(), i64::from(x), i64::from(y));
        }
    }
    let tooltip = tooltip(cx, scale)?;
    let place = (pixels(WIDTH - 230.0), pixels(360.0));
    imageops::replace(&mut sheet, &tooltip, i64::from(place.0), i64::from(place.1));
    sheet.save(out)?;
    println!("wrote {}", out.display());
    Ok(())
}

fn main() -> Result<(), Failure> {
    let mut arguments = std::env::args().skip(1);
    let out = arguments.next().ok_or("give the folder to write to")?;
    let scale: f32 = arguments.next().as_deref().unwrap_or("2").parse()?;
    let only = arguments.next();
    std::fs::create_dir_all(&out)?;
    let mut cx = HeadlessAppContext::with_platform(
        text_system(),
        Arc::new(Assets),
        platform::current_headless_renderer,
    );
    cx.update(|cx| {
        gpui::init(cx);
        init(cx);
        cx.set_reduce_motion(true);
    });
    let shown = ThemeChoice::ALL
        .into_iter()
        .filter(|choice| *choice != ThemeChoice::System);
    for choice in shown {
        let theme = format!("{choice:?}").to_lowercase();
        if only.as_ref().is_some_and(|only| *only != theme) {
            continue;
        }
        cx.update(|cx| set_theme(choice, cx));
        let file = format!("{theme}@{scale}x.png");
        draw(&mut cx, scale, &Path::new(&out).join(file))?;
    }
    Ok(())
}
