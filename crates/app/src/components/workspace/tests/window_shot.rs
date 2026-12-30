//! Draws the whole main window to a PNG file without opening one, for
//! looking over a layout change before and after.
//!
//! `WINDOW_SHOT=/tmp/window.png cargo test -p melorrhagia window_shot --
//! --ignored --nocapture`
//!
//! | Variable | Sets |
//! | --- | --- |
//! | `WINDOW_SHOT` | The PNG file to write |
//! | `WINDOW_SHOT_PANELS` | Open panels as in `playlist,browser,mixer` |
//! | `WINDOW_SHOT_THEME` | `clot`, `gauze`, `flesh` or `vein` |
//! | `WINDOW_SHOT_SIZE` | Window size in logical pixels, as in `1440x900` |
//! | `WINDOW_SHOT_SCALE` | Picture pixels per logical pixel |
//! | `WINDOW_SHOT_LAYOUT` | `default` for the panel positions of a new project |
//! | `WINDOW_SHOT_PROJECT` | A project file to show, panels included, instead of the demo |
//! | `WINDOW_SHOT_PATTERN` | Name of the pattern to select. The last one by default |
//!
//! `capture_scenes` draws every scene of `window_shot/scenes.rs` in one run.
//! `scripts/blood/capture.sh` runs it, once for each theme:
//!
//! | Variable | Sets |
//! | --- | --- |
//! | `WINDOW_SCENES_OUT` | Folder the pictures go to, as `<theme>/<scene>.png` |
//! | `WINDOW_SCENES` | Scenes to draw, as words their names hold. All by default |
//! | `WINDOW_SCENES_THEMES` | Themes as in `clot,gauze`. All by default |

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use gpui::HeadlessAppContext;
use studio_state::ChannelSelection;

use scenes::{NOT_CAPTURED, SCENES};
use stage::{Opening, Stage};

use super::*;

mod clip_bench;
mod demo;
mod panel_bench;
mod plugins;
mod scenes;
mod stage;
#[path = "../../../../../panels/examples/plugin_gallery/themes.rs"]
mod themes;

const SCENES_OUT: &str = "WINDOW_SCENES_OUT";
const SCENE_WORDS: &str = "WINDOW_SCENES";
const SCENE_THEMES: &str = "WINDOW_SCENES_THEMES";
/// Window of a scene. All tracks of the song fit.
const SCENE_SIZE: (f32, f32) = (1600.0, 1000.0);
const SCENE_PROJECT: &str = "Night drive.osp";
const OUT: &str = "WINDOW_SHOT";
const PANELS: &str = "WINDOW_SHOT_PANELS";
const THEME: &str = "WINDOW_SHOT_THEME";
const SIZE: &str = "WINDOW_SHOT_SIZE";
const SCALE: &str = "WINDOW_SHOT_SCALE";
const LAYOUT: &str = "WINDOW_SHOT_LAYOUT";
const PROJECT: &str = "WINDOW_SHOT_PROJECT";
const PATTERN: &str = "WINDOW_SHOT_PATTERN";
const DEFAULT_LAYOUT: &str = "default";
const DEFAULT_SIZE: (f32, f32) = (2000.0, 1125.0);
/// Lets the engine bridge poll and the window settle.
const SETTLE: Duration = Duration::from_millis(100);
const SETTLE_ROUNDS: usize = 5;

/// Panels shown when `WINDOW_SHOT_PANELS` is not set.
const SHOWN: [PanelKind; 4] = [
    PanelKind::Playlist,
    PanelKind::Browser,
    PanelKind::ChannelRack,
    PanelKind::PianoRoll,
];
/// Panel corners and sizes inside the desk of a 2000x1125 window: the rack
/// over the bottom left, the piano roll at the right, the mixer between.
const PLACED: [(PanelKind, [f32; 4]); 3] = [
    (PanelKind::ChannelRack, [44.0, 590.0, 530.0, 254.0]),
    (PanelKind::PianoRoll, [940.0, 80.0, 800.0, 716.0]),
    (PanelKind::Mixer, [44.0, 560.0, 1200.0, 440.0]),
];

fn option(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// The choice whose name is `word`, in any case.
fn named<T: std::fmt::Debug + Copy>(choices: &[T], word: &str) -> T {
    *choices
        .iter()
        .find(|choice| format!("{choice:?}").eq_ignore_ascii_case(word.trim()))
        .expect("a panel or theme name")
}

#[test]
#[ignore = "developer tool; set WINDOW_SHOT to a PNG path"]
fn window_shot() {
    let out = option(OUT).expect("WINDOW_SHOT names the PNG file to write");
    let kinds = DEFAULT_PANELS.map(|panel| panel.kind);
    let shown: Vec<PanelKind> = option(PANELS).map_or(SHOWN.to_vec(), |list| {
        list.split(',').map(|word| named(&kinds, word)).collect()
    });
    let theme = option(THEME).map_or(ThemeChoice::Clot, |word| named(&ThemeChoice::ALL, &word));
    let (width, height) = option(SIZE).map_or(DEFAULT_SIZE, |size| {
        let (width, height) = size.split_once('x').expect("a size like 2000x1125");
        (width.parse().unwrap(), height.parse().unwrap())
    });
    let scale = option(SCALE).map_or(1.0, |scale| scale.parse().unwrap());
    let placed: &[_] = if option(LAYOUT).as_deref() == Some(DEFAULT_LAYOUT) {
        &[]
    } else {
        &PLACED
    };

    let folder = tempfile::tempdir().unwrap();
    let path = option(PROJECT).map_or_else(
        || {
            let path = folder.path().join("window-shot.osp");
            studio_project::save_project(&demo::project(placed, &shown), &path).unwrap();
            path
        },
        PathBuf::from,
    );
    let wanted = option(PATTERN);

    let mut cx = stage::headless();
    cx.update(|cx| {
        gpui::init(cx);
        studio_ui::init(cx);
        studio_ui::set_theme(theme, cx);
        studio_utils::paths::isolate_config_dir();
        let engine = Recorder {
            commands: Commands::default(),
            state: EngineState::default(),
        };
        AppState::init(cx, Some(Box::new(engine)));
        cx.bind_keys(keymap::key_bindings());
    });
    let window = cx
        .open_window(gpui::size(px(width), px(height)), |window, cx| {
            let launch = Launch {
                options: LaunchOptions {
                    project: Some(path),
                    song: true,
                    ..LaunchOptions::default()
                },
                started: Instant::now(),
                settings: AppSettings::default(),
                audio_error: None,
                midi: Rc::new(crate::audio::midi::Midir),
                autosave: None,
            };
            let workspace = cx.new(|cx| Workspace::new(launch, window, cx));
            let host = studio_ui::TooltipHost::mount(workspace, window, cx);
            cx.new(|cx| Root::new(host, window, cx))
        })
        .unwrap();
    cx.simulate_window_scale_factor_change(window.into(), scale);
    let settle = |cx: &mut HeadlessAppContext| {
        for _ in 0..SETTLE_ROUNDS {
            cx.advance_clock(SETTLE);
            cx.run_until_parked();
        }
    };
    settle(&mut cx);
    cx.update(|cx| {
        let state = AppState::global(cx);
        let project = state.project.read(cx).project();
        assert!(!project.playlist.clips.is_empty(), "the song did not open");
        let selected = wanted
            .as_ref()
            .map_or(project.patterns.last(), |name| {
                project.patterns.iter().find(|p| p.name == *name)
            })
            .expect("a pattern of that name");
        let (pattern, channel) = (selected.id, selected.lanes[0].channel);
        state.workspace.clone().update(cx, |workspace, cx| {
            workspace.set_current_pattern(pattern, cx);
            workspace.set_selected_channels(ChannelSelection::from_slice(&[channel]), cx);
        });
    });
    settle(&mut cx);
    cx.capture_screenshot(window.into())
        .unwrap()
        .save(&out)
        .unwrap();
    println!("wrote {out}");
}

/// The config folder of the scenes, which they may empty. The settings show
/// its path, so the script names one inside its own scratch folder: the same
/// relative path each time. Without that it is a new folder.
fn config_dir() -> PathBuf {
    option(studio_utils::config::CONFIG_DIR_ENV)
        .map(PathBuf::from)
        .filter(|path| path.is_relative())
        .map_or_else(
            || studio_utils::paths::isolate_config_dir().to_path_buf(),
            |path| {
                std::fs::create_dir_all(&path).unwrap();
                path
            },
        )
}

/// Leaves the config folder as on a first launch, so a scene does not depend
/// on the ones before it.
fn empty(folder: &Path) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            std::fs::remove_dir_all(path).unwrap();
        } else {
            std::fs::remove_file(path).unwrap();
        }
    }
}

#[test]
#[ignore = "developer tool; run scripts/blood/capture.sh"]
fn capture_scenes() {
    // The filter that runs `window_shot` alone picks this test too.
    let Some(out) = option(SCENES_OUT).map(PathBuf::from) else {
        println!("no scenes drawn: {SCENES_OUT} names no folder");
        return;
    };
    let words = option(SCENE_WORDS).unwrap_or_default();
    let words: Vec<&str> = words.split_whitespace().collect();
    let themes = themes::parse(&option(SCENE_THEMES).unwrap_or_default()).unwrap();
    let config = config_dir();
    let project = tempfile::tempdir().unwrap();
    let project = project.path().join(SCENE_PROJECT);
    let mut failed = Vec::new();
    for (theme, folder) in themes {
        let folder = out.join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        for scene in SCENES {
            if !words.is_empty() && !words.iter().any(|word| scene.name.contains(word)) {
                continue;
            }
            empty(&config);
            let saved = scenes::save(scene.start, &project);
            let drawn = catch_unwind(AssertUnwindSafe(|| {
                let mut stage = Stage::open(&Opening {
                    theme,
                    size: SCENE_SIZE,
                    project: saved.then_some(project.as_path()),
                });
                (scene.run)(&mut stage);
                let path = folder.join(format!("{}.png", scene.name));
                stage.picture().save(path).unwrap();
            }));
            if drawn.is_err() {
                failed.push(format!("{}/{}", folder.display(), scene.name));
            }
        }
    }
    assert!(failed.is_empty(), "no picture of {}", failed.join(", "));
}

/// Prints the scenes, then what has no picture.
#[test]
#[ignore = "developer tool; run scripts/blood/capture.sh --list"]
fn list_scenes() {
    for scene in SCENES {
        println!("scene\t{}", scene.name);
    }
    for (part, reason) in NOT_CAPTURED {
        println!("skipped\t{part}\t{reason}");
    }
}
