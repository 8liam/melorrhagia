//! The main window without a screen: opened in one state, driven like a user
//! would, and drawn to a picture.

use std::path::Path;

use gpui::component::Theme;
use gpui::component::scroll::ScrollbarMode;
use gpui::{
    Bounds, Context, HeadlessAppContext, MouseDownEvent, Pixels, PlatformTextSystem, Point,
    TestDispatcher, Window, platform,
};
use image::RgbaImage;
use std::sync::Arc;
use studio_core::StereoPeak;

use super::super::frame_bench::Playback;
use super::*;

/// Lets the engine bridge poll and the window settle.
const SETTLE: Duration = Duration::from_millis(100);
const SETTLE_ROUNDS: usize = 8;
/// Pixels a menu or a dialog changes at least when it opens. A press that
/// missed changes fewer: a selected row, or the look of one button.
const OPENED_PIXELS: usize = 9_000;
/// Loudest and quietest of the levels a playing engine reports.
const LEVELS: (f32, f32) = (0.9, 0.3);
const LEVEL_STEP: f32 = 0.13;
const LOUDNESS: f32 = -11.5;
const CPU_LOAD: f32 = 0.23;

/// The text system of the platform. The macOS platform only starts on the main
/// thread, which the test runner keeps, so its text system is built directly.
fn text_system() -> Arc<dyn PlatformTextSystem> {
    #[cfg(target_os = "macos")]
    return Arc::new(gpui_apple::AppleTextSystem::new());
    #[cfg(not(target_os = "macos"))]
    return platform::current_platform(true).text_system();
}

/// An app context that can draw, with nothing opened in it yet.
pub(super) fn headless() -> HeadlessAppContext {
    HeadlessAppContext::with_platform(
        text_system(),
        Arc::new(studio_ui::Assets),
        platform::current_headless_renderer,
    )
}

/// What a [`Stage`] opens with.
pub(super) struct Opening<'a> {
    pub(super) theme: ThemeChoice,
    pub(super) size: (f32, f32),
    /// The project file, or none for the new project of a first launch.
    pub(super) project: Option<&'a Path>,
}

/// The main window and everything needed to work it. The context is dropped
/// last: it checks that the handles before it are gone.
pub(super) struct Stage {
    pub(super) workspace: Entity<Workspace>,
    pub(super) engine: Rc<RefCell<EngineState>>,
    pub(super) cx: VisualTestContext,
    _headless: HeadlessAppContext,
}

impl Stage {
    pub(super) fn open(opening: &Opening<'_>) -> Self {
        let mut headless = headless();
        let engine = Rc::new(RefCell::new(EngineState::default()));
        let control = Playback::new(engine.clone());
        headless.update(|cx| {
            gpui::init(cx);
            studio_ui::init(cx);
            studio_ui::set_theme(opening.theme, cx);
            // Scrollbars fade by the real clock, so how far they got would
            // depend on how busy the computer is.
            cx.set_reduce_motion(true);
            Theme::update(cx, |theme| theme.scrollbar_mode = ScrollbarMode::Always);
            AppState::init(cx, Some(Box::new(control)));
            crate::plugins::PluginLibrary::init_with(plugins::catalog(), cx);
            studio_state::set_link_dialog(studio_panels::link_dialog::open_link, cx);
            cx.bind_keys(keymap::key_bindings());
        });
        let built = Rc::new(RefCell::new(None));
        let slot = built.clone();
        let (width, height) = opening.size;
        let project = opening.project.map(Path::to_path_buf);
        let window = headless
            .open_window(gpui::size(px(width), px(height)), |window, cx| {
                let launch = Launch {
                    options: LaunchOptions {
                        song: project.is_some(),
                        project,
                        ..LaunchOptions::default()
                    },
                    started: Instant::now(),
                    settings: AppSettings::default(),
                    audio_error: None,
                    midi: Rc::new(crate::audio::midi::Midir),
                    autosave: None,
                };
                let workspace = cx.new(|cx| Workspace::new(launch, window, cx));
                *slot.borrow_mut() = Some(workspace.clone());
                let host = studio_ui::TooltipHost::mount(workspace, window, cx);
                cx.new(|cx| Root::new(host, window, cx))
            })
            .unwrap();
        // The headless context draws but cannot press keys or the mouse. The
        // test context can, so it is pointed at the same app.
        let mut test = TestAppContext::build(TestDispatcher::new(0), None);
        test.app = headless.app.clone();
        test.background_executor = headless.background_executor.clone();
        test.foreground_executor = headless.foreground_executor.clone();
        let mut stage = Self {
            workspace: built.borrow_mut().take().unwrap(),
            engine,
            cx: VisualTestContext::from_window(window.into(), &test),
            _headless: headless,
        };
        stage.cx.update(|window, _| window.activate_window());
        stage.settle();
        stage
    }

    /// Runs animations and timers for a moment.
    pub(super) fn settle(&mut self) {
        for _ in 0..SETTLE_ROUNDS {
            self.advance(SETTLE);
        }
    }

    pub(super) fn advance(&mut self, time: Duration) {
        // An engine that stops counting looks like a stalled device.
        self.engine.borrow_mut().callbacks += 1;
        self.cx.background_executor.advance_clock(time);
        self.cx.run_until_parked();
        // There is no display to ask for the next frame.
        self.cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        self.cx.run_until_parked();
    }

    pub(super) fn picture(&mut self) -> RgbaImage {
        self.cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            window.render_to_image().unwrap()
        })
    }

    pub(super) fn act(
        &mut self,
        action: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>),
    ) {
        let workspace = self.workspace.clone();
        self.cx.update(|window, cx| {
            workspace.update(cx, |workspace, cx| action(workspace, window, cx));
        });
        self.settle();
    }

    pub(super) fn keys(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.settle();
    }

    pub(super) fn write(&mut self, text: &str) {
        self.cx.simulate_input(text);
        self.settle();
    }

    /// Where the element that names itself `selector` is.
    pub(super) fn bounds(&mut self, selector: &'static str) -> Bounds<Pixels> {
        let bounds = self.cx.debug_bounds(selector);
        assert!(bounds.is_some(), "{selector} is not on screen");
        bounds.unwrap()
    }

    pub(super) fn click(&mut self, at: Point<Pixels>) {
        self.press(at, MouseButton::Left);
    }

    pub(super) fn right_click(&mut self, at: Point<Pixels>) {
        self.press(at, MouseButton::Right);
    }

    fn press(&mut self, at: Point<Pixels>, button: MouseButton) {
        let modifiers = Modifiers::default();
        self.cx.simulate_mouse_move(at, None, modifiers);
        self.cx.simulate_mouse_down(at, button, modifiers);
        self.cx.simulate_mouse_up(at, button, modifiers);
        self.settle();
    }

    /// Drags from one place to another and keeps the button down.
    pub(super) fn hold(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        let modifiers = Modifiers::default();
        self.cx.simulate_mouse_move(from, None, modifiers);
        self.cx
            .simulate_mouse_down(from, MouseButton::Left, modifiers);
        self.cx
            .simulate_mouse_move(to, MouseButton::Left, modifiers);
        self.settle();
    }

    pub(super) fn double_click(&mut self, at: Point<Pixels>) {
        self.click(at);
        self.cx.simulate_event(MouseDownEvent {
            position: at,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count: 2,
            first_mouse: false,
        });
        self.cx
            .simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        self.settle();
    }

    pub(super) fn hover(&mut self, at: Point<Pixels>) {
        self.cx.simulate_mouse_move(at, None, Modifiers::default());
        self.settle();
    }

    /// Runs `open` and makes sure something the size of a menu came up.
    pub(super) fn opens(&mut self, open: impl FnOnce(&mut Self)) {
        let before = self.picture();
        open(self);
        let after = self.picture();
        let changed = before
            .pixels()
            .zip(after.pixels())
            .filter(|(before, after)| before != after)
            .count();
        assert!(
            changed >= OPENED_PIXELS,
            "nothing opened: {changed} pixels changed"
        );
    }

    /// Runs `open` and makes sure a dialog is up after it.
    pub(super) fn opens_dialog(&mut self, open: impl FnOnce(&mut Self)) {
        open(self);
        assert!(
            self.cx.update(|window, cx| window.has_active_dialog(cx)),
            "no dialog opened"
        );
    }

    /// Makes the engine report playback at `playhead`, with every channel and
    /// mixer track sounding. The transport moves up to it, then holds still.
    pub(super) fn play(&mut self, playhead: studio_core::Tick, seconds: f64) {
        let tempo = self
            .cx
            .update(|_, cx| AppState::global(cx).project.read(cx).project().tempo);
        {
            let mut state = self.engine.borrow_mut();
            state.tempo = tempo;
            state.playing = true;
            state.playhead = studio_core::Tick(playhead.0.saturating_sub(1));
            state.position_seconds = seconds;
            state.mode = PlayMode::Song;
            state.cpu_load = CPU_LOAD;
            state.loudness = Some(LOUDNESS);
            let level = |index: usize| {
                let (loudest, quietest) = LEVELS;
                loudest - (index as f32 * LEVEL_STEP) % (loudest - quietest)
            };
            for (index, meter) in state.meters.iter_mut().enumerate() {
                *meter = StereoPeak {
                    left: level(index),
                    right: level(index + 1),
                };
            }
            for (index, rms) in state.rms.iter_mut().enumerate() {
                *rms = StereoPeak {
                    left: level(index) / 2.0,
                    right: level(index + 1) / 2.0,
                };
            }
            for (index, activity) in state.channel_activity.iter_mut().enumerate() {
                *activity = level(index);
            }
        }
        self.advance(SETTLE);
        self.engine.borrow_mut().playhead = playhead;
        self.settle();
    }
}
