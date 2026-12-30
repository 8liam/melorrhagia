//! What frames of the browser with 50,000 files and of the settings cost in
//! the main window. `daw/app/panel_bench.blood` does the same moves in the same
//! window, so the two print lines that can be compared.
//!
//! ```text
//! PANEL_BENCH_FOLDER=fifty cargo test -p melorrhagia --release panel_bench \
//!     -- --ignored --nocapture
//! ```
//!
//! The folder holds the five folders in [`FOLDERS`] with 10,000 sounds each.

use studio_state::SettingsTab;
use studio_state::actions::OpenSettings;

use super::clip_bench::{TICK, at, direction, measure, picture, report, wheel};
use super::scenes::{Start, save};
use super::stage::{Opening, Stage};
use super::*;

const FOLDER: &str = "PANEL_BENCH_FOLDER";
const ROOT_ROW: &str = "browser-row-fifty";
/// From the last to the first, so that opening one moves none of the others.
const FOLDERS: [&str; 5] = [
    "browser-row-Snares",
    "browser-row-Loops",
    "browser-row-Kicks",
    "browser-row-Hats",
    "browser-row-Claps",
];
const LIST: (f32, f32) = (100.0, 500.0);
const NEAR: f32 = 24.0;
const FAR: f32 = 2_400.0;
/// Far enough from the top that no step runs into it.
const START: f32 = 240_000.0;
const WORDS: &str = "kicks 0123";
const OPENINGS: usize = 100;

#[test]
#[ignore = "timing bench; run in release"]
fn panel_bench() {
    let sounds = PathBuf::from(option(FOLDER).expect("a folder with 50,000 sounds"));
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
    let none = Modifiers::default();
    stage.act(|_, _, cx| {
        let library = AppState::global(cx).library.clone();
        library.update(cx, |store, cx| store.add_folder(sounds, cx).unwrap());
    });
    while stage.cx.debug_bounds(ROOT_ROW).is_none() {
        stage.settle();
    }
    stage.settle();
    for row in std::iter::once(ROOT_ROW).chain(FOLDERS) {
        let row = stage.bounds(row).center();
        stage.click(row);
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

    let field = stage.bounds("browser-search").center();
    stage.click(field);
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
