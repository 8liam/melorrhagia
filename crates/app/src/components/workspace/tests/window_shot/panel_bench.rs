//! What frames of the browser with 50,000 files and of the settings cost in
//! the main window. `daw/app/panel_bench.blood` does the same moves in the same
//! window, so the two print lines that can be compared.
//!
//! ```text
//! cargo test -p melorrhagia --release panel_bench -- --ignored --nocapture
//! ```
//!
//! The sounds lie where the user's presets do, because the app scans that
//! folder at once. The scan of any other waits on a second thread for the
//! window to take its results, and a test has one thread.

use studio_state::SettingsTab;
use studio_state::actions::OpenSettings;

use super::clip_bench::{TICK, at, direction, measure, picture, report, wheel};
use super::scenes::{Start, save};
use super::stage::{Opening, Stage};
use super::*;

const FOLDERS: [&str; 5] = ["Claps", "Hats", "Kicks", "Loops", "Snares"];
/// The row of the user's presets, below the packs and the shipped presets. A
/// release build records no places of elements, so they are written out.
const ROOT_ROW: (f32, f32) = (60.0, 207.0);
const FOLDER_X: f32 = 70.0;
const ROW: f32 = 24.0;
const SEARCH: (f32, f32) = (90.0, 980.0);
const SOUNDS_EACH: usize = 10_000;
const LIST: (f32, f32) = (100.0, 500.0);
const NEAR: f32 = 24.0;
const FAR: f32 = 2_400.0;
/// Far enough from the top that no step runs into it.
const START: f32 = 240_000.0;
const WORDS: &str = "kicks 0123";
const OPENINGS: usize = 100;

/// Fills the folder of the user's presets with empty sounds.
fn write_sounds() {
    let root = studio_library::presets::user_root().unwrap();
    for name in FOLDERS {
        let folder = root.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        for index in 0..SOUNDS_EACH {
            std::fs::write(folder.join(format!("{name} {index:05}.wav")), []).unwrap();
        }
    }
}

#[test]
#[ignore = "timing bench; run in release"]
fn panel_bench() {
    config_dir();
    write_sounds();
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
    let none = Modifiers::default();
    stage.click(at(ROOT_ROW));
    // From the last to the first, so that opening one moves none of the others.
    let mut row = ROOT_ROW.1 + ROW * FOLDERS.len() as f32;
    for _ in FOLDERS {
        stage.click(at((FOLDER_X, row)));
        row -= ROW;
    }
    picture(stage, "browser-opened");
    measure("browser, rest", stage, |_, _| {});
    wheel(stage, LIST, (0.0, -START), none);
    stage.settle();
    measure("browser, scroll", stage, |stage, index| {
        wheel(stage, LIST, (0.0, -NEAR * direction(index)), none);
    });
    measure("browser, scroll 100 rows a frame", stage, |stage, index| {
        wheel(stage, LIST, (0.0, -FAR * direction(index)), none);
    });
    picture(stage, "browser-scrolled");

    stage.click(at(SEARCH));
    measure("browser, type a search", stage, |stage, index| {
        let step = index % (2 * WORDS.len());
        match WORDS.get(step..=step) {
            Some(letter) => stage.cx.simulate_input(letter),
            None => stage.cx.simulate_keystrokes("backspace"),
        }
    });
    stage.write(WORDS);
    picture(stage, "browser-found");
    stage.cx.simulate_mouse_move(at(LIST), None, none);

    for tab in [SettingsTab::Midi, SettingsTab::Appearance] {
        let mut first = Vec::new();
        let mut next = Vec::new();
        for _ in 0..OPENINGS {
            let started = Instant::now();
            stage.cx.dispatch_action(OpenSettings { tab });
            stage.advance(TICK);
            first.push(started.elapsed().as_secs_f64() * 1e6);
            let started = Instant::now();
            stage.advance(TICK);
            next.push(started.elapsed().as_secs_f64() * 1e6);
            stage.keys("escape");
        }
        report(&format!("settings, open {tab:?}"), first);
        report(&format!("settings, the frame after {tab:?}"), next);
    }
    stage.cx.dispatch_action(OpenSettings {
        tab: SettingsTab::Midi,
    });
    stage.settle();
    picture(stage, "settings");
}
