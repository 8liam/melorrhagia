//! What frames of the pitch, audio and automation editors cost in the main
//! window, on long material. `daw/app/clip_bench.blood` does the same moves in
//! the same window, so the two print lines that can be compared.
//!
//! ```text
//! CLIP_BENCH_STEREO=long.wav CLIP_BENCH_VOICE=voice.wav \
//!     cargo test -p melorrhagia --release clip_bench -- --ignored --nocapture
//! ```
//!
//! A tick is all work of the interface thread for one event and its frame:
//! the event, render, layout and paint. Nothing reaches the screen.

use gpui::{Point, ScrollDelta, ScrollEvent};
use studio_core::{AutomationField, AutomationPoint, CurveShape, Tick};
use studio_state::PitchSource;

use super::scenes::{Start, audio_clip, open_automation_editor, save};
use super::stage::{Opening, Stage};
use super::*;

const STEREO: &str = "CLIP_BENCH_STEREO";
const VOICE: &str = "CLIP_BENCH_VOICE";
pub(super) const TICK: Duration = Duration::from_millis(16);
const FRAMES: usize = 400;
const WARM: usize = 40;
/// Frames before a move turns back.
const TURN: usize = 30;
const SCROLL: f32 = 24.0;
const DRAG_STEP: f32 = 3.0;
/// Points of the wheel that zoom the pitch editor from five minutes to about
/// five seconds.
const NOTES_ZOOM: f32 = ZOOMED_LINES * WHEEL_LINE;
const ZOOMED_LINES: f32 = 28.0;
const WHEEL_LINE: f32 = 16.0;
const PERCENTILES: [usize; 3] = [50, 95, 99];
/// Middle of a floating editor, the first moment of the pitch editor, and its
/// first note once zoomed.
const MIDDLE: (f32, f32) = (900.0, 500.0);
const FIRST_MOMENT: (f32, f32) = (331.5, 400.0);
const FIRST_NOTE: (f32, f32) = (396.0, 474.0);
const POINTS: u64 = 5_000;
const POINT_TICKS: u64 = 12;
/// The point in the middle of the envelope, whose value is one half.
const MIDDLE_POINT: (f32, f32) = (724.6, 380.5);

pub(super) fn at(place: (f32, f32)) -> Point<gpui::Pixels> {
    gpui::point(px(place.0), px(place.1))
}

/// Goes up and down between 0 and `TURN`.
fn swing(index: usize) -> f32 {
    let step = index % (2 * TURN);
    step.min(2 * TURN - step) as f32
}

pub(super) fn direction(index: usize) -> f32 {
    if (index / TURN).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    }
}

pub(super) fn wheel(
    stage: &mut Stage,
    place: (f32, f32),
    delta: (f32, f32),
    modifiers: Modifiers,
) {
    stage.cx.simulate_event(ScrollEvent {
        position: at(place),
        delta: ScrollDelta::Pixels(gpui::point(px(delta.0), px(delta.1))),
        modifiers,
        ..Default::default()
    });
}

pub(super) fn measure(name: &str, stage: &mut Stage, mut act: impl FnMut(&mut Stage, usize)) {
    let mut times = Vec::with_capacity(FRAMES);
    for index in 0..WARM + FRAMES {
        let started = Instant::now();
        act(stage, index);
        stage.advance(TICK);
        if index >= WARM {
            times.push(started.elapsed().as_secs_f64() * 1e6);
        }
    }
    report(name, times);
}

/// Prints the shares of times in microseconds.
pub(super) fn report(name: &str, mut times: Vec<f64>) {
    times.sort_unstable_by(f64::total_cmp);
    let [p50, p95, p99] = PERCENTILES.map(|percent| times[(times.len() - 1) * percent / 100]);
    println!("{name}: p50 {p50:.0} us, p95 {p95:.0} us, p99 {p99:.0} us");
}

/// Drags from `place` up and down, and lets go where it began.
fn measure_drag(name: &str, stage: &mut Stage, place: (f32, f32)) {
    let none = Modifiers::default();
    stage.cx.simulate_mouse_move(at(place), None, none);
    stage
        .cx
        .simulate_mouse_down(at(place), MouseButton::Left, none);
    measure(name, stage, |stage, index| {
        let to = (place.0, place.1 - swing(index) * DRAG_STEP);
        stage
            .cx
            .simulate_mouse_move(at(to), MouseButton::Left, none);
    });
    stage
        .cx
        .simulate_mouse_move(at(place), MouseButton::Left, none);
    stage
        .cx
        .simulate_mouse_up(at(place), MouseButton::Left, none);
    stage.settle();
}

pub(super) fn picture(stage: &mut Stage, name: &str) {
    if let Some(folder) = option(SCENES_OUT) {
        let path = PathBuf::from(folder).join(format!("{name}.png"));
        stage.picture().save(path).unwrap();
    }
}

fn fill_automation(stage: &mut Stage) {
    stage.act(|_, _, cx| {
        let store = AppState::global(cx).project.clone();
        store.update(cx, |store, cx| {
            let id = store.project().automation[0].id;
            let points = (0..POINTS)
                .map(|index| AutomationPoint {
                    time: Tick(index * POINT_TICKS),
                    value: 0.5 + 0.3 * ((index as f32 - POINTS as f32 / 2.0) * 0.01).sin(),
                    shape: CurveShape::Single,
                    tension: 0.0,
                })
                .collect();
            let field = AutomationField::Points(points);
            store
                .apply(studio_core::Edit::SetAutomation { id, field }, cx)
                .unwrap();
        });
    });
}

#[test]
#[ignore = "timing bench; run in release"]
fn clip_bench() {
    let stereo = PathBuf::from(option(STEREO).expect("a long stereo file"));
    let voice = PathBuf::from(option(VOICE).expect("a long sung file"));
    config_dir();
    let folder = tempfile::tempdir().unwrap();
    let project = folder.path().join(SCENE_PROJECT);
    assert!(save(
        Start::Song(&[PanelKind::Playlist, PanelKind::Browser]),
        &project
    ));
    let mut stage = Stage::open(&Opening {
        theme: ThemeChoice::Clot,
        size: SCENE_SIZE,
        project: Some(project.as_path()),
    });
    let stage = &mut stage;
    let secondary = stage.cx.update(|_, cx| Modifiers::secondary_key(cx));

    stage.act(|_, _, cx| {
        let workspace = AppState::global(cx).workspace.clone();
        workspace.update(cx, |state, cx| state.open_audio_editor(stereo, None, cx));
    });
    wheel(stage, MIDDLE, (0.0, SCROLL), secondary);
    stage.settle();
    picture(stage, "audio");
    measure("audio, scroll", stage, |stage, index| {
        let delta = (SCROLL * direction(index), 0.0);
        wheel(stage, MIDDLE, delta, Modifiers::default());
    });
    measure("audio, zoom", stage, |stage, index| {
        let delta = if index.is_multiple_of(2) {
            SCROLL
        } else {
            -SCROLL
        };
        wheel(stage, MIDDLE, (0.0, delta), secondary);
    });
    measure("audio, rest", stage, |_, _| {});

    let clip = audio_clip(stage);
    stage.act(|_, _, cx| {
        let workspace = AppState::global(cx).workspace.clone();
        workspace.update(cx, |state, cx| {
            state.set_panel_visible(PanelKind::AudioEditor, false, cx);
            let source = PitchSource {
                path: voice,
                clip: Some(clip),
            };
            state.open_pitch_editor(source, cx);
        });
    });
    wheel(stage, FIRST_MOMENT, (0.0, WHEEL_LINE), secondary);
    stage.settle();
    picture(stage, "pitch");
    measure("pitch, scroll", stage, |stage, index| {
        let delta = (SCROLL * direction(index), 0.0);
        wheel(stage, MIDDLE, delta, Modifiers::default());
    });
    wheel(stage, FIRST_MOMENT, (0.0, NOTES_ZOOM), secondary);
    wheel(stage, FIRST_MOMENT, (1e6, 0.0), Modifiers::default());
    stage.settle();
    picture(stage, "pitch-near");
    measure_drag("pitch, drag a note", stage, FIRST_NOTE);
    picture(stage, "pitch-dragged");
    stage.keys("secondary-a");
    measure_drag("pitch, drag all notes", stage, FIRST_NOTE);
    measure("pitch, rest", stage, |_, _| {});

    stage.act(|_, _, cx| {
        let workspace = AppState::global(cx).workspace.clone();
        workspace.update(cx, |state, cx| {
            state.set_panel_visible(PanelKind::PitchEditor, false, cx);
        });
    });
    fill_automation(stage);
    open_automation_editor(stage);
    picture(stage, "automation");
    measure_drag("automation, drag a point", stage, MIDDLE_POINT);
    stage.keys("secondary-a");
    measure_drag("automation, drag all points", stage, MIDDLE_POINT);
    picture(stage, "automation-dragged");
    measure("automation, rest", stage, |_, _| {});
}
