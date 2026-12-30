//! Every part of the app that has a picture, by name.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32};

use gpui::component::notification::Notification;
use gpui::{Pixels, Point, TextRun};
use studio_core::{
    AutomationField, AutomationPoint, ClipId, ClipSource, CurveShape, Edit, LinkTarget, PanelKind,
    ProcessorKey, RecordingPosition, Tick, TransportControl,
};
use studio_state::actions::{ControllerLinks, OpenHelp, OpenSettings, ShowPluginPicker};
use studio_state::menu::MAIN_MENU;
use studio_state::{PitchSource, SettingsTab};

use super::stage::Stage;
use super::*;
use crate::components::workspace::export::open_progress_dialog;
use crate::components::workspace::types::{ExportFormat, Pending};

/// Ticks of a segment that `shape_automation` makes.
const SHAPED_TICKS: u64 = 192;

/// What the window holds when a scene starts.
#[derive(Clone, Copy)]
pub(super) enum Start {
    /// The demo song with these panels open.
    Song(&'static [PanelKind]),
    /// The new project of a first launch.
    New,
}

/// One picture: how the window starts and what is done in it.
pub(super) struct Scene {
    pub(super) name: &'static str,
    pub(super) start: Start,
    pub(super) run: fn(&mut Stage),
}

const fn scene(name: &'static str, start: Start, run: fn(&mut Stage)) -> Scene {
    Scene { name, start, run }
}

/// Every part that is visible and has no picture, and why.
pub(super) const NOT_CAPTURED: [(&str, &str); 8] = [
    (
        "native menu bar (macOS)",
        "drawn by the system; the same menus are the menu-main scenes",
    ),
    (
        "open, save and folder dialogs",
        "drawn by the operating system",
    ),
    (
        "window title bar, dock icon and app switcher",
        "drawn by the system around the window",
    ),
    (
        "windows of CLAP, VST3 and Audio Unit plugins",
        "drawn by the plugin; our dialog around parameters is the plugin-editor scene",
    ),
    (
        "most submenus, and the menus inside plugin and audio editors",
        "menu-main-submenu and plugin-editor-presets stand for them: all use one menu component",
    ),
    (
        "sandbox entry in the menus of a loaded plugin",
        "needs a third-party plugin on this computer",
    ),
    (
        "website, installers and app icon",
        "not part of the running app",
    ),
    (
        "mouse cursors",
        "drawn by the system, and not part of a window's picture",
    ),
];

/// Panel corners and sizes inside the desk of a 1600x1000 window.
pub(super) const PLACED: [(PanelKind, [f32; 4]); 6] = [
    (PanelKind::ChannelRack, [30.0, 500.0, 620.0, 380.0]),
    (PanelKind::PianoRoll, [560.0, 60.0, 780.0, 640.0]),
    (PanelKind::Mixer, [20.0, 400.0, 1330.0, 490.0]),
    (PanelKind::AudioEditor, [60.0, 80.0, 1240.0, 700.0]),
    (PanelKind::PitchEditor, [60.0, 80.0, 1240.0, 700.0]),
    (PanelKind::Performance, [60.0, 60.0, 1240.0, 700.0]),
];

const MAIN: Start = Start::Song(&[
    PanelKind::Playlist,
    PanelKind::Browser,
    PanelKind::ChannelRack,
    PanelKind::PianoRoll,
]);
const PLAYLIST: Start = Start::Song(&[PanelKind::Playlist, PanelKind::Browser]);
const RACK: Start = Start::Song(&[
    PanelKind::Playlist,
    PanelKind::Browser,
    PanelKind::ChannelRack,
]);
const PIANO: Start = Start::Song(&[
    PanelKind::Playlist,
    PanelKind::Browser,
    PanelKind::PianoRoll,
]);
const MIXER: Start = Start::Song(&[PanelKind::Playlist, PanelKind::Browser, PanelKind::Mixer]);
const LIVE: Start = Start::Song(&[
    PanelKind::Playlist,
    PanelKind::Browser,
    PanelKind::ChannelRack,
    PanelKind::Mixer,
]);
const PERFORMANCE: Start = Start::Song(&[
    PanelKind::Playlist,
    PanelKind::Browser,
    PanelKind::Performance,
]);

/// Points of the window. Everything left of and above them has a fixed size.
mod at {
    pub(super) const TRANSPORT_PLAY: (f32, f32) = (453.0, 21.0);
    pub(super) const TRANSPORT_RECORD: (f32, f32) = (521.0, 21.0);
    pub(super) const TIME_SIGNATURE: (f32, f32) = (418.0, 63.0);
    pub(super) const SNAP: (f32, f32) = (757.0, 63.0);
    pub(super) const PATTERN_MENU: (f32, f32) = (810.0, 63.0);
    pub(super) const PATTERN_LIST: (f32, f32) = (880.0, 63.0);
    pub(super) const PLAYLIST_MENU: (f32, f32) = (234.0, 95.0);
    pub(super) const BROWSER_MENU: (f32, f32) = (18.0, 95.0);
    pub(super) const PICKER_PATTERN: (f32, f32) = (290.0, 169.0);
    pub(super) const TRACK_HEADER: (f32, f32) = (440.0, 230.0);
    /// The flag of the marker "Verse", on bar 9.
    pub(super) const MARKER: (f32, f32) = (688.0, 138.0);
    /// The type icon of the pattern clip "Kick" on bar 5.
    pub(super) const PATTERN_CLIP: (f32, f32) = (600.0, 155.0);
    /// The type icon of the audio clip "Vocal" on bar 21.
    pub(super) const AUDIO_CLIP: (f32, f32) = (968.0, 804.0);
    /// The track inspector on the right of the mixer.
    pub(super) const EFFECT_SLOT: (f32, f32) = (1373.0, 551.0);
    pub(super) const EMPTY_SLOT: (f32, f32) = (1373.0, 623.0);
    pub(super) const TRACK_OUTPUT: (f32, f32) = (1483.0, 792.0);
    pub(super) const ADD_SEND: (f32, f32) = (1461.0, 877.0);
    pub(super) const ROUTE_HERE: (f32, f32) = (1461.0, 940.0);
    /// Entries of the menus that make controllers.
    pub(super) const CREATE_PEAK: (f32, f32) = (578.0, 891.0);
    pub(super) const CREATE_FORMULA: (f32, f32) = (578.0, 919.0);
    pub(super) const CREATE_XY: (f32, f32) = (578.0, 948.0);
    pub(super) const CREATE_ENVELOPE: (f32, f32) = (509.0, 918.0);
    pub(super) const CREATE_KEYBOARD: (f32, f32) = (509.0, 946.0);
    pub(super) const PITCH_SCALE: (f32, f32) = (442.0, 210.0);
    pub(super) const PITCH_NOTE: (f32, f32) = (595.0, 787.0);
    pub(super) const PITCH_DRAGGED: (f32, f32) = (640.0, 627.0);
    /// The point after the held segment of `shape_automation`.
    pub(super) const ENVELOPE_POINT: (f32, f32) = (714.5, 295.0);
    pub(super) const ENVELOPE_DRAGGED: (f32, f32) = (752.0, 400.0);
    pub(super) const LAUNCH_BAR: (f32, f32) = (497.0, 155.0);
    pub(super) const RACK_ADD: (f32, f32) = (407.0, 948.0);
    pub(super) const GRAPH_TARGET: (f32, f32) = (595.0, 600.0);
    pub(super) const PIANO_CHANNEL: (f32, f32) = (1188.0, 158.0);
    pub(super) const PIANO_COLOR: (f32, f32) = (817.0, 188.0);
    pub(super) const PIANO_LANE: (f32, f32) = (812.0, 600.0);
    /// The second note of the pattern "Kick" in the piano roll.
    pub(super) const NOTE: (f32, f32) = (968.0, 378.0);
    pub(super) const PRESETS: (f32, f32) = (933.0, 131.0);
    pub(super) const PRESET_BROWSER: (f32, f32) = (863.0, 131.0);
    /// Entry "Rename and color..." of the track menu.
    pub(super) const TRACK_RENAME: (f32, f32) = (514.0, 247.0);
    /// Panel title bars, from the corner of the panel.
    pub(super) const RACK_OPTIONS: (f32, f32) = (15.0, 14.0);
    pub(super) const RACK_FILTER: (f32, f32) = (170.0, 14.0);
    pub(super) const PIANO_MENU: (f32, f32) = (15.0, 14.0);
    pub(super) const PIANO_TOOLS: (f32, f32) = (38.0, 14.0);
}

fn spot((x, y): (f32, f32)) -> Point<Pixels> {
    point(px(x), px(y))
}

/// A point of a floating panel, from its corner.
fn in_panel(stage: &mut Stage, kind: PanelKind, (x, y): (f32, f32)) -> Point<Pixels> {
    let desk = stage.bounds("desk").origin;
    let (_, [left, top, ..]) = PLACED
        .into_iter()
        .find(|(placed, _)| *placed == kind)
        .unwrap();
    desk + point(px(left + x), px(top + y))
}

/// The middle of the toolbar's word for menu `index`. The words follow the
/// font, so they are measured.
fn menu_word(stage: &mut Stage, index: usize) -> Point<Pixels> {
    /// Size the words are measured at, and the room around one at that size.
    const MEASURED: f32 = 12.0;
    const AROUND: f32 = 18.0;
    let bounds = stage.bounds("toolbar-menu-words");
    let widths: Vec<f32> = stage.cx.update(|window, _| {
        let style = window.text_style();
        MAIN_MENU
            .iter()
            .map(|spec| {
                let run = TextRun {
                    len: spec.label.len(),
                    font: style.font(),
                    color: style.color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let line =
                    window
                        .text_system()
                        .shape_line(spec.label.into(), px(MEASURED), &[run], None);
                f32::from(line.width) + AROUND
            })
            .collect()
    });
    let before: f32 = widths[..index].iter().sum();
    let share = (before + widths[index] / 2.0) / widths.iter().sum::<f32>();
    point(bounds.left() + bounds.size.width * share, bounds.center().y)
}

fn main_menu(stage: &mut Stage, index: usize) {
    let word = menu_word(stage, index);
    stage.opens(|stage| stage.click(word));
}

fn menu_at(stage: &mut Stage, place: (f32, f32)) {
    stage.opens(|stage| stage.click(spot(place)));
}

fn context_menu_at(stage: &mut Stage, place: Point<Pixels>) {
    stage.opens(|stage| stage.right_click(place));
}

fn settings(stage: &mut Stage, tab: SettingsTab) {
    stage.opens_dialog(|stage| {
        stage.cx.dispatch_action(OpenSettings { tab });
        stage.settle();
    });
}

pub(super) fn audio_clip(stage: &mut Stage) -> ClipId {
    stage.cx.update(|_, cx| {
        let project = AppState::global(cx).project.read(cx).project();
        project
            .playlist
            .clips
            .iter()
            .find(|clip| matches!(clip.source, ClipSource::Audio { .. }))
            .unwrap()
            .id
    })
}

fn sample() -> PathBuf {
    studio_library::packs::root()
        .unwrap()
        .join("Loops/Break - 140 BPM.wav")
}

fn notice(stage: &mut Stage, notice: Notification) {
    stage.opens(|stage| stage.act(|_, window, cx| window.push_notification(notice, cx)));
}

fn select_effects_track(stage: &mut Stage) {
    let strip = stage.bounds("mixer-strip-7");
    stage.click(point(strip.center().x, strip.top() + px(8.0)));
}

/// Too narrow for the menu words, which then fold into one button.
const NARROW: (f32, f32) = (1000.0, 700.0);
/// Bar 22, beat 3 of the song at 124 BPM.
const PLAYHEAD: Tick = Tick(21 * 384 + 2 * 96);
const PLAYHEAD_SECONDS: f64 = 41.613;
const PROGRESS_PERMILLE: u32 = 620;

fn record(stage: &mut Stage, elapsed: Option<Tick>) {
    stage.act(|_, _, cx| {
        let workspace = AppState::global(cx).workspace.clone();
        workspace.update(cx, |state, cx| {
            state.record_armed = true;
            state.count_in = elapsed.is_none();
            cx.notify();
        });
    });
    stage.play(PLAYHEAD, PLAYHEAD_SECONDS);
    let origin = Tick(PLAYHEAD.0 - elapsed.unwrap_or(Tick::ZERO).0);
    stage.engine.borrow_mut().recording = Some(RecordingPosition {
        origin,
        elapsed: elapsed.unwrap_or(Tick::ZERO),
        started_at: elapsed.map(|_| Instant::now()),
    });
    stage.settle();
}

fn play(stage: &mut Stage) {
    stage.play(PLAYHEAD, PLAYHEAD_SECONDS);
}

pub(super) const SCENES: &[Scene] = &[
    scene("main", MAIN, |_| {}),
    scene("main-new-project", Start::New, |_| {}),
    scene("main-narrow", MAIN, |stage| {
        let (width, height) = NARROW;
        stage.cx.simulate_resize(gpui::size(px(width), px(height)));
        stage.settle();
    }),
    scene("playing", LIVE, |stage| {
        play(stage);
        select_effects_track(stage);
    }),
    scene("recording", LIVE, |stage| record(stage, Some(Tick(384)))),
    scene("count-in", LIVE, |stage| record(stage, None)),
    scene("playlist", PLAYLIST, |_| {}),
    scene("playlist-selection", PLAYLIST, |stage| {
        stage.act(|this, window, cx| this.focus_panel(PanelKind::Playlist, window, cx));
        stage.keys("secondary-a");
    }),
    scene("channel-rack-steps", RACK, |_| {}),
    scene("channel-rack-graph", RACK, rack_graph),
    scene("piano-roll", PIANO, |_| {}),
    scene("piano-roll-selection", PIANO, |stage| {
        stage.act(|this, window, cx| this.focus_panel(PanelKind::PianoRoll, window, cx));
        stage.keys("secondary-a");
    }),
    scene("mixer", MIXER, |_| {}),
    scene("mixer-effects-and-sends", MIXER, select_effects_track),
    scene("mixer-rename", MIXER, |stage| {
        select_effects_track(stage);
        stage.keys("f2");
    }),
    scene("browser", PLAYLIST, |stage| {
        let folder = stage.bounds("browser-row-Packs");
        stage.click(folder.center());
        let folder = stage.bounds("browser-row-Drums");
        stage.click(folder.center());
        let folder = stage.bounds("browser-row-Kicks");
        stage.click(folder.center());
        stage.keys("down");
    }),
    scene("browser-project", PLAYLIST, |stage| browser_tab(stage, 1)),
    scene("browser-plugins", PLAYLIST, |stage| browser_tab(stage, 2)),
    scene("browser-presets", PLAYLIST, |stage| browser_tab(stage, 3)),
    scene("browser-starred-empty", PLAYLIST, |stage| {
        browser_tab(stage, 4)
    }),
    scene("browser-search", PLAYLIST, |stage| {
        browser_search(stage, "clap")
    }),
    scene("browser-search-empty", PLAYLIST, |stage| {
        browser_search(stage, "qqqq");
    }),
    scene("audio-editor", PLAYLIST, |stage| {
        open_audio_editor(stage);
        stage.keys("secondary-a");
    }),
    scene("audio-editor-empty", PLAYLIST, |stage| {
        show(stage, PanelKind::AudioEditor);
    }),
    scene("pitch-editor", PLAYLIST, open_pitch_editor),
    scene("pitch-editor-drag", PLAYLIST, |stage| {
        open_pitch_editor(stage);
        stage.hold(spot(at::PITCH_NOTE), spot(at::PITCH_DRAGGED));
    }),
    scene("pitch-editor-empty", PLAYLIST, |stage| {
        show(stage, PanelKind::PitchEditor);
    }),
    scene("performance", PERFORMANCE, |_| {}),
    scene("performance-playing", PERFORMANCE, |stage| {
        launch_clips(stage);
        play(stage);
    }),
    scene("performance-empty", Start::New, |stage| {
        show(stage, PanelKind::Performance);
    }),
    scene("panel-minimized", MAIN, |stage| {
        let (_, [_, _, width, _]) = PLACED[1];
        let button = in_panel(stage, PanelKind::PianoRoll, (width - 54.0, 14.0));
        stage.opens(|stage| stage.click(button));
    }),
    scene("panel-maximized", MAIN, |stage| {
        let (_, [_, _, width, _]) = PLACED[1];
        let button = in_panel(stage, PanelKind::PianoRoll, (width - 34.0, 14.0));
        stage.opens(|stage| stage.click(button));
    }),
    scene("no-panels", MAIN, |stage| {
        stage.act(|_, _, cx| {
            let workspace = AppState::global(cx).workspace.clone();
            workspace.update(cx, |state, cx| {
                for kind in DEFAULT_PANELS.map(|panel| panel.kind) {
                    state.set_panel_visible(kind, false, cx);
                }
            });
        });
    }),
    scene("control-focus", MIXER, |stage| {
        // A mouse press leaves the focus with the panel, so it is moved here.
        // A key press then makes the line around the control visible.
        stage.act(|_, window, cx| window.focus_next(cx));
        stage.keys("tab tab");
        assert!(
            stage
                .cx
                .update(|window, _| studio_ui::control_focused(window)),
            "no control has the focus"
        );
    }),
    scene("drag-sample", RACK, |stage| {
        let folder = stage.bounds("browser-row-Packs");
        stage.click(folder.center());
        let folder = stage.bounds("browser-row-Loops");
        stage.click(folder.center());
        let from = stage.bounds("browser-row-Break - 140 BPM.wav").center();
        let to = stage.bounds("rack-name-2").center();
        let modifiers = Modifiers::default();
        stage.cx.simulate_mouse_move(from, None, modifiers);
        stage
            .cx
            .simulate_mouse_down(from, MouseButton::Left, modifiers);
        for share in [0.1, 0.5, 1.0] {
            let place = from + (to - from) * share;
            stage
                .cx
                .simulate_mouse_move(place, MouseButton::Left, modifiers);
        }
        stage.settle();
    }),
    scene("tooltip", PLAYLIST, |stage| {
        let before = stage.picture();
        stage.hover(spot(at::TRANSPORT_PLAY));
        assert!(before != stage.picture(), "no tooltip came up");
    }),
    scene("debug-overlay", LIVE, |stage| {
        play(stage);
        stage.act(|this, _, cx| {
            this.overlay.fix_times();
            this.overlay.set_shown(true, cx);
        });
    }),
    // Notifications
    scene("notice-info", PLAYLIST, |stage| {
        notice(stage, Notification::info("The export was cancelled."));
    }),
    scene("notice-success", PLAYLIST, |stage| {
        notice(stage, Notification::success("Exported Night drive.wav"));
    }),
    scene("notice-warning", PLAYLIST, |stage| {
        notice(
            stage,
            Notification::warning("There is nothing to export yet."),
        );
    }),
    scene("notice-error", PLAYLIST, |stage| {
        notice(
            stage,
            Notification::error("Could not open the project: the file is not there."),
        );
    }),
    scene("notice-audio-fault", PLAYLIST, |stage| {
        stage.opens(|stage| {
            stage.act(|this, window, cx| {
                this.audio_notice("The audio device was lost.".to_owned(), window, cx);
            });
        });
    }),
    scene("notice-star", PLAYLIST, |stage| {
        stage.opens(|stage| {
            stage.advance(STAR_PROMPT_DELAY);
            stage.settle();
        });
    }),
    // Dialogs
    scene("settings-midi", PLAYLIST, |s| {
        settings(s, SettingsTab::Midi)
    }),
    scene("settings-audio", PLAYLIST, |s| {
        settings(s, SettingsTab::Audio)
    }),
    scene("settings-general", PLAYLIST, |s| {
        settings(s, SettingsTab::General);
    }),
    scene("settings-file", PLAYLIST, |s| {
        settings(s, SettingsTab::File)
    }),
    scene("settings-project", PLAYLIST, |s| {
        settings(s, SettingsTab::Project);
    }),
    scene("settings-info", PLAYLIST, |s| {
        settings(s, SettingsTab::Info)
    }),
    scene("settings-about", PLAYLIST, |s| {
        settings(s, SettingsTab::About)
    }),
    scene("settings-appearance", PLAYLIST, |s| {
        settings(s, SettingsTab::Appearance);
    }),
    scene("settings-open-list", PLAYLIST, |stage| {
        settings(stage, SettingsTab::Appearance);
        let field = stage.bounds("settings-theme").center();
        stage.opens(|stage| stage.click(field));
    }),
    scene("plugins", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| {
            stage.act(|_, window, cx| crate::components::plugins_dialog::open(window, cx));
        });
    }),
    scene("plugin-picker", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| {
            stage.cx.dispatch_action(ShowPluginPicker);
            stage.settle();
        });
    }),
    scene("plugin-editor", MIXER, plugin_editor),
    scene("plugin-editor-presets", MIXER, |stage| {
        plugin_editor(stage);
        menu_at(stage, at::PRESETS);
    }),
    scene("plugin-editor-preset-browser", MIXER, |stage| {
        plugin_editor(stage);
        menu_at(stage, at::PRESET_BROWSER);
    }),
    scene("controller-peak", MIXER, |stage| {
        mixer_controller(stage, at::CREATE_PEAK);
    }),
    scene("controller-formula", MIXER, |stage| {
        mixer_controller(stage, at::CREATE_FORMULA);
    }),
    scene("controller-xy", MIXER, |stage| {
        mixer_controller(stage, at::CREATE_XY);
    }),
    scene("controller-envelope", RACK, |stage| {
        channel_controller(stage, at::CREATE_ENVELOPE);
    }),
    scene("controller-keyboard", RACK, |stage| {
        channel_controller(stage, at::CREATE_KEYBOARD);
    }),
    scene("export", PLAYLIST, |stage| {
        export(stage, ExportFormat::Wav16)
    }),
    scene("export-mp3", PLAYLIST, |stage| {
        export(stage, ExportFormat::Mp3)
    }),
    scene("export-progress", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| {
            stage.act(|_, window, cx| {
                let done = Arc::new(AtomicU32::new(PROGRESS_PERMILLE));
                open_progress_dialog(&done, &Arc::new(AtomicBool::new(false)), window, cx);
            });
        });
    }),
    scene("command-palette", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| stage.keys("secondary-shift-p"));
    }),
    scene("command-palette-no-match", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| stage.keys("secondary-shift-p"));
        stage.write("qqqq");
    }),
    scene("shortcuts", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| {
            stage.cx.dispatch_action(OpenHelp);
            stage.settle();
        });
    }),
    scene("confirm-save", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| {
            stage.keys("secondary-shift-c");
            stage.act(|this, window, cx| this.request(Pending::OpenPicked, window, cx));
        });
    }),
    scene("recovery", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| {
            stage.act(|this, window, cx| {
                this.offer_recovery(PathBuf::from("backup.osp"), None, false, None, window, cx);
            });
        });
    }),
    scene("clip-properties", PLAYLIST, |stage| {
        stage.act(|this, window, cx| this.focus_panel(PanelKind::Playlist, window, cx));
        stage.keys("secondary-a");
        stage.opens(|stage| stage.keys("f2"));
    }),
    scene("note-properties", PIANO, |stage| {
        stage.opens(|stage| stage.double_click(spot(at::NOTE)));
    }),
    scene("track-properties", PLAYLIST, |stage| {
        context_menu_at(stage, spot(at::TRACK_HEADER));
        stage.opens(|stage| stage.click(spot(at::TRACK_RENAME)));
    }),
    scene("rename", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| stage.keys("f2"));
    }),
    scene("audio-to-midi", PLAYLIST, audio_to_midi),
    scene("audio-to-midi-chords", PLAYLIST, |stage| {
        audio_to_midi(stage);
        stage.settle();
        stage.keys("tab right space");
    }),
    scene("channel-settings", RACK, |stage| {
        let name = stage.bounds("rack-name-0").center();
        stage.opens_dialog(|stage| stage.click(name));
    }),
    scene("automation-editor", PLAYLIST, open_automation_editor),
    scene("automation-editor-curves", PLAYLIST, |stage| {
        shape_automation(stage);
        open_automation_editor(stage);
        stage.click(spot(at::ENVELOPE_POINT));
    }),
    scene("automation-editor-drag", PLAYLIST, |stage| {
        shape_automation(stage);
        open_automation_editor(stage);
        stage.hold(spot(at::ENVELOPE_POINT), spot(at::ENVELOPE_DRAGGED));
    }),
    scene("link-to-controller", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| {
            stage.act(|_, window, cx| {
                let action = studio_core::LinkAction::Transport(TransportControl::Play);
                studio_panels::link_dialog::open_link(LinkTarget::Action(action), window, cx);
            });
        });
    }),
    scene("controller-links", PLAYLIST, |stage| {
        stage.opens_dialog(|stage| {
            stage.cx.dispatch_action(ControllerLinks);
            stage.settle();
        });
    }),
    // Menus
    scene("menu-main-file", PLAYLIST, |stage| main_menu(stage, 0)),
    scene("menu-main-edit", PLAYLIST, |stage| main_menu(stage, 1)),
    scene("menu-main-add", PLAYLIST, |stage| main_menu(stage, 2)),
    scene("menu-main-patterns", PLAYLIST, |stage| main_menu(stage, 3)),
    scene("menu-main-view", PLAYLIST, |stage| main_menu(stage, 4)),
    scene("menu-main-options", PLAYLIST, |stage| main_menu(stage, 5)),
    scene("menu-main-tools", PLAYLIST, |stage| main_menu(stage, 6)),
    scene("menu-main-help", PLAYLIST, |stage| main_menu(stage, 7)),
    scene("menu-main-submenu", PLAYLIST, |stage| {
        main_menu(stage, 0);
        stage.opens(|stage| stage.keys("down right"));
    }),
    scene("menu-record", PLAYLIST, |stage| {
        let before = stage.picture();
        stage.right_click(spot(at::TRANSPORT_RECORD));
        assert!(before != stage.picture(), "no menu opened");
    }),
    scene("menu-time-signature", PLAYLIST, |stage| {
        context_menu_at(stage, spot(at::TIME_SIGNATURE));
    }),
    scene("menu-tempo", PLAYLIST, |stage| {
        let tempo = stage.bounds("toolbar-tempo").center();
        context_menu_at(stage, tempo);
    }),
    scene("menu-snap", PLAYLIST, |stage| menu_at(stage, at::SNAP)),
    scene("menu-pattern", PLAYLIST, |stage| {
        menu_at(stage, at::PATTERN_MENU);
    }),
    scene("menu-pattern-list", PLAYLIST, |stage| {
        menu_at(stage, at::PATTERN_LIST);
    }),
    scene("menu-browser", PLAYLIST, |stage| {
        menu_at(stage, at::BROWSER_MENU);
    }),
    scene("menu-browser-file", PLAYLIST, |stage| {
        let folder = stage.bounds("browser-row-Packs");
        stage.click(folder.center());
        let folder = stage.bounds("browser-row-Loops");
        stage.click(folder.center());
        let file = stage.bounds("browser-row-Break - 140 BPM.wav").center();
        context_menu_at(stage, file);
    }),
    scene("menu-playlist", PLAYLIST, |stage| {
        menu_at(stage, at::PLAYLIST_MENU);
    }),
    scene("menu-pattern-picker", PLAYLIST, |stage| {
        context_menu_at(stage, spot(at::PICKER_PATTERN));
    }),
    scene("menu-playlist-track", PLAYLIST, |stage| {
        context_menu_at(stage, spot(at::TRACK_HEADER));
    }),
    scene("menu-playlist-marker", PLAYLIST, |stage| {
        context_menu_at(stage, spot(at::MARKER));
    }),
    scene("menu-pattern-clip", PLAYLIST, |stage| {
        menu_at(stage, at::PATTERN_CLIP);
    }),
    scene("menu-audio-clip", PLAYLIST, |stage| {
        menu_at(stage, at::AUDIO_CLIP);
    }),
    scene("menu-pitch-scale", PLAYLIST, |stage| {
        open_pitch_editor(stage);
        menu_at(stage, at::PITCH_SCALE);
    }),
    scene("menu-piano-roll-channel", PIANO, |stage| {
        menu_at(stage, at::PIANO_CHANNEL);
    }),
    scene("menu-piano-roll-color", PIANO, |stage| {
        menu_at(stage, at::PIANO_COLOR);
    }),
    scene("menu-piano-roll-lane", PIANO, |stage| {
        menu_at(stage, at::PIANO_LANE);
    }),
    scene("menu-channel-graph", RACK, |stage| {
        rack_graph(stage);
        menu_at(stage, at::GRAPH_TARGET);
    }),
    scene("menu-add-channel", RACK, |stage| {
        menu_at(stage, at::RACK_ADD);
    }),
    scene("menu-performance-quantize", PERFORMANCE, |stage| {
        menu_at(stage, at::LAUNCH_BAR);
    }),
    scene("menu-channel", RACK, channel_menu),
    scene("menu-channel-mute", RACK, |stage| {
        let mute = stage.bounds("rack-mute-1").center();
        let before = stage.picture();
        stage.right_click(mute);
        assert!(before != stage.picture(), "no menu opened");
    }),
    scene("menu-channel-rack", RACK, |stage| {
        let place = in_panel(stage, PanelKind::ChannelRack, at::RACK_OPTIONS);
        stage.opens(|stage| stage.click(place));
    }),
    scene("menu-channel-filter", RACK, |stage| {
        let place = in_panel(stage, PanelKind::ChannelRack, at::RACK_FILTER);
        let before = stage.picture();
        stage.click(place);
        assert!(before != stage.picture(), "no menu opened");
    }),
    scene("menu-piano-roll", PIANO, |stage| {
        let place = in_panel(stage, PanelKind::PianoRoll, at::PIANO_MENU);
        stage.opens(|stage| stage.click(place));
    }),
    scene("menu-piano-roll-tools", PIANO, |stage| {
        let place = in_panel(stage, PanelKind::PianoRoll, at::PIANO_TOOLS);
        stage.opens(|stage| stage.click(place));
    }),
    scene("menu-mixer", MIXER, |stage| {
        let place = in_panel(stage, PanelKind::Mixer, at::RACK_OPTIONS);
        stage.opens(|stage| stage.click(place));
    }),
    scene("menu-mixer-track", MIXER, mixer_track_menu),
    scene("menu-effect-slot", MIXER, |stage| {
        inspector_menu(stage, at::EFFECT_SLOT);
    }),
    scene("menu-effect-slot-empty", MIXER, |stage| {
        inspector_menu(stage, at::EMPTY_SLOT);
    }),
    scene("menu-track-output", MIXER, |stage| {
        inspector_menu(stage, at::TRACK_OUTPUT);
    }),
    scene("menu-add-send", MIXER, |stage| {
        inspector_menu(stage, at::ADD_SEND);
    }),
    scene("menu-route-track", MIXER, |stage| {
        inspector_menu(stage, at::ROUTE_HERE);
    }),
    scene("menu-fader", MIXER, |stage| {
        let place = fader(stage);
        context_menu_at(stage, place);
    }),
    scene("menu-performance-slot", PERFORMANCE, |stage| {
        let slot = launch_slot(stage);
        context_menu_at(stage, slot);
    }),
];

fn show(stage: &mut Stage, kind: PanelKind) {
    stage.opens(|stage| {
        stage.act(|this, window, cx| this.set_panel(kind, true, window, cx));
    });
}

fn browser_tab(stage: &mut Stage, index: usize) {
    /// Tabs of equal width.
    const TABS: f32 = 5.0;
    let tabs = stage.bounds("browser-tabs");
    let share = (index as f32 + 0.5) / TABS;
    stage.click(point(
        tabs.left() + tabs.size.width * share,
        tabs.center().y,
    ));
}

fn browser_search(stage: &mut Stage, text: &str) {
    let field = stage.bounds("browser-search").center();
    stage.click(field);
    stage.write(text);
}

fn open_audio_editor(stage: &mut Stage) {
    stage.opens(|stage| {
        stage.act(|_, _, cx| {
            let workspace = AppState::global(cx).workspace.clone();
            workspace.update(cx, |state, cx| state.open_audio_editor(sample(), None, cx));
        });
        stage.settle();
    });
}

fn export(stage: &mut Stage, format: ExportFormat) {
    stage.opens_dialog(|stage| {
        stage.act(|this, window, cx| this.export(format, window, cx));
    });
}

fn audio_to_midi(stage: &mut Stage) {
    let clip = audio_clip(stage);
    stage.opens_dialog(|stage| {
        stage.act(|this, window, cx| this.convert_to_midi(clip, window, cx));
    });
}

/// The editor of a controller made with the entry at `place` of a mixer
/// track's menu.
fn mixer_controller(stage: &mut Stage, place: (f32, f32)) {
    mixer_track_menu(stage);
    stage.opens_dialog(|stage| stage.click(spot(place)));
}

/// The same with the menu of a channel.
fn channel_controller(stage: &mut Stage, place: (f32, f32)) {
    channel_menu(stage);
    stage.opens_dialog(|stage| stage.click(spot(place)));
}

fn mixer_track_menu(stage: &mut Stage) {
    let strip = stage.bounds("mixer-strip-3");
    context_menu_at(stage, point(strip.center().x, strip.top() + px(26.0)));
}

/// The handle of the fader of mixer track 3, which is at 0 dB.
fn fader(stage: &mut Stage) -> Point<Pixels> {
    let fader = stage.bounds("mixer-fader-3");
    point(fader.left() + px(16.0), fader.center().y)
}

fn channel_menu(stage: &mut Stage) {
    let name = stage.bounds("rack-name-1").center();
    context_menu_at(stage, name);
}

fn inspector_menu(stage: &mut Stage, place: (f32, f32)) {
    select_effects_track(stage);
    menu_at(stage, place);
}

fn plugin_editor(stage: &mut Stage) {
    let slot = stage.cx.update(|_, cx| {
        let project = AppState::global(cx).project.read(cx).project();
        let track = &project.mixer.tracks[usize::from(demo::EFFECTS_TRACK.0)];
        track.effects[0].id
    });
    stage.opens_dialog(|stage| {
        stage.act(|_, window, cx| {
            let key = ProcessorKey::Effect(slot);
            studio_panels::ParamEditor::open(key, "Equalizer".to_owned(), window, cx);
        });
    });
}

pub(super) fn open_automation_editor(stage: &mut Stage) {
    stage.opens_dialog(|stage| {
        stage.act(|_, window, cx| {
            let project = AppState::global(cx).project.read(cx).project();
            let id = project.automation[0].id;
            studio_editors::AutomationEditor::open(id, window, cx);
        });
    });
}

/// Gives the first envelope a segment of every shape, half a bar each.
fn shape_automation(stage: &mut Stage) {
    const POINTS: [(CurveShape, f32, f32); 7] = [
        (CurveShape::Single, 0.5, 0.1),
        (CurveShape::DoubleCurve, -0.6, 0.9),
        (CurveShape::Hold, 0.0, 0.2),
        (CurveShape::Stairs, 0.0, 0.8),
        (CurveShape::Smooth, 0.0, 0.3),
        (CurveShape::Pulse, 0.2, 0.9),
        (CurveShape::Single, 0.0, 0.4),
    ];
    stage.act(|_, _, cx| {
        let store = AppState::global(cx).project.clone();
        store.update(cx, |store, cx| {
            let id = store.project().automation[0].id;
            let points = (0..)
                .zip(POINTS)
                .map(|(index, (shape, tension, value))| AutomationPoint {
                    time: Tick(index * SHAPED_TICKS),
                    value,
                    shape,
                    tension,
                })
                .collect();
            let field = AutomationField::Points(points);
            store.apply(Edit::SetAutomation { id, field }, cx).unwrap();
        });
    });
}

fn open_pitch_editor(stage: &mut Stage) {
    let clip = audio_clip(stage);
    stage.act(|_, _, cx| {
        let workspace = AppState::global(cx).workspace.clone();
        workspace.update(cx, |state, cx| {
            let source = PitchSource {
                path: sample(),
                clip: Some(clip),
            };
            state.open_pitch_editor(source, cx);
        });
    });
    stage.settle();
}

fn rack_graph(stage: &mut Stage) {
    stage.opens(|stage| {
        let name = stage.bounds("rack-select-0");
        stage.click(name.center());
        stage.keys("secondary-k");
    });
}

/// The first slot of the launch grid's second track.
fn launch_slot(stage: &mut Stage) -> Point<Pixels> {
    let track = stage.cx.update(|_, cx| {
        let project = AppState::global(cx).project.read(cx).project();
        project.playlist.tracks[1].id
    });
    // Selectors live as long as the program.
    let selector: &'static str = format!("performance-slot-{}-0", track.0).leak();
    stage.bounds(selector).center()
}

/// Two clips that play and one that waits for its bar.
fn launch_clips(stage: &mut Stage) {
    use studio_core::audio::{LaunchLane, LaunchPlaying, LaunchQueued};
    let tracks: Vec<_> = stage.cx.update(|_, cx| {
        let project = AppState::global(cx).project.read(cx).project();
        let tracks = project.playlist.tracks.iter().take(3);
        tracks.map(|track| track.id).collect()
    });
    let mut state = stage.engine.borrow_mut();
    for (index, track) in tracks.into_iter().enumerate() {
        let waits = index == 2;
        state.launch.lanes[index] = Some(LaunchLane {
            track,
            playing: (!waits).then_some(LaunchPlaying {
                scene: index as u8,
                start: Tick(20 * 384),
                pass: Tick(20 * 384),
                length: Tick(4 * 384),
            }),
            queued: waits.then_some(LaunchQueued {
                scene: Some(1),
                at: Tick(22 * 384),
            }),
        });
    }
}

/// Writes the project a scene starts with, if it has one.
pub(super) fn save(start: Start, path: &Path) -> bool {
    let Start::Song(panels) = start else {
        return false;
    };
    let mut project = demo::project(&PLACED, panels);
    demo::dress(&mut project);
    studio_project::save_project(&project, path).unwrap();
    true
}
