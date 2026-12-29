//! Draws every mark of `studio_ui::blood` at several sizes in all four themes
//! to a PNG file, without opening a window.
//!
//! `cargo run -p studio-ui --example blood_gallery -- /tmp/gallery.png`

use std::error::Error;
use std::sync::Arc;

use gpui::{
    AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement, ParentElement as _, Pixels,
    PlatformTextSystem, Render, SharedString, Styled as _, Window, canvas, div, platform, point,
    px, size,
};
use image::RgbaImage;
use studio_core::ThemeChoice;
use studio_ui::blood::{self, Drips, Flow, Ink, Seed, Shade};
use studio_ui::{ThemeColors, theme};

const WIDTH: f32 = 1000.0;
const HEIGHT: f32 = 860.0;
const SCALE: f32 = 2.0;
const LEFT: f32 = 24.0;
const LABEL_SIZE: f32 = 11.0;
/// Seconds of flow the drips are shown at.
const DRIP_TIME: f32 = 40.0;

/// Mark names and where they stand.
const LABELS: [(&str, f32, f32); 13] = [
    ("smear, five shades", LEFT, 8.0),
    ("smear, 3 to 88 px", 340.0, 8.0),
    ("smear up", 830.0, 8.0),
    ("dried", 340.0, 262.0),
    ("pool", LEFT, 262.0),
    ("frame", LEFT, 400.0),
    ("splat", 340.0, 400.0),
    ("drips", 700.0, 400.0),
    ("stroke", LEFT, 520.0),
    ("curve", 340.0, 520.0),
    ("arc and ring", 700.0, 520.0),
    ("wet_fill and dried_fill", LEFT, 690.0),
    ("backdrop", 700.0, 690.0),
];

struct Gallery;

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = theme(cx).colors;
        let labels = LABELS.map(|(name, x, y)| {
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .text_size(px(LABEL_SIZE))
                .text_color(colors.text_muted)
                .child(SharedString::from(name))
        });
        div()
            .size_full()
            .relative()
            .bg(colors.panel)
            .font_family(studio_ui::HAND)
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| marks(bounds, &colors, window),
                )
                .absolute()
                .inset_0(),
            )
            .children(labels)
    }
}

fn marks(page: Bounds<Pixels>, colors: &ThemeColors, window: &mut Window) {
    let at = |x: f32, y: f32| page.origin + point(px(x), px(y));
    let area = |x: f32, y: f32, width: f32, height: f32| {
        Bounds::new(at(x, y), size(px(width), px(height)))
    };
    let seed = |name: &str, index: usize| Seed::of((name, index));
    let arterial = Shade::Arterial.ink(colors);
    let venous = Shade::Venous.ink(colors);

    for (row, shade) in Shade::ALL.into_iter().enumerate() {
        let y = 28.0 + 44.0 * row as f32;
        let ink = shade.ink(colors);
        blood::smear(
            area(LEFT, y, 180.0, 32.0),
            Flow::Right,
            ink,
            seed("shade", row),
            window,
        );
        blood::smear(
            area(LEFT + 200.0, y, 70.0, 14.0),
            Flow::Right,
            ink,
            seed("thin", row),
            window,
        );
        blood::smear(
            area(LEFT + 200.0, y + 18.0, 30.0, 14.0),
            Flow::Right,
            ink,
            seed("short", row),
            window,
        );
    }
    let mut y = 28.0;
    for (index, height) in [3.0, 6.0, 10.0, 16.0, 26.0, 88.0].into_iter().enumerate() {
        blood::smear(
            area(340.0, y, 300.0, height),
            Flow::Right,
            venous,
            seed("size", index),
            window,
        );
        blood::smear(
            area(660.0, y, height * 3.0 + 8.0, height.min(44.0)),
            Flow::Right,
            arterial,
            seed("dab", index),
            window,
        );
        y += height + 10.0;
    }
    for (index, width) in [4.0, 8.0, 14.0, 24.0, 36.0].into_iter().enumerate() {
        let x = 830.0 + 30.0 * index as f32;
        blood::smear(
            area(
                x,
                28.0 + 24.0 * index as f32,
                width,
                220.0 - 24.0 * index as f32,
            ),
            Flow::Up,
            arterial,
            seed("up", index),
            window,
        );
    }
    for (index, height) in [8.0, 16.0, 40.0].into_iter().enumerate() {
        blood::smear(
            area(340.0, 282.0 + 26.0 * index as f32, 300.0, height),
            Flow::Right,
            venous.dried(),
            seed("dried", index),
            window,
        );
    }
    let faces = [
        (arterial, 90.0, 30.0),
        (Ink::wet(colors.tool_face), 90.0, 30.0),
        (venous, 40.0, 40.0),
        (Shade::Clot.ink(colors), 16.0, 60.0),
        (Shade::Dried.ink(colors), 14.0, 14.0),
        (arterial, 8.0, 8.0),
    ];
    let mut x = LEFT;
    for (index, (ink, width, height)) in faces.into_iter().enumerate() {
        blood::pool(
            area(x, 282.0, width, height),
            ink,
            seed("pool", index),
            window,
        );
        blood::pool(
            area(x, 350.0, width, height.min(26.0)),
            ink.dried(),
            seed("dry pool", index),
            window,
        );
        x += width + 10.0;
    }
    for (index, (width, height)) in [(120.0, 70.0), (70.0, 24.0), (20.0, 20.0)]
        .into_iter()
        .enumerate()
    {
        let x = LEFT + [0.0, 136.0, 222.0][index];
        blood::frame(
            area(x, 422.0, width, height),
            px(1.5 + 0.5 * index as f32),
            Shade::Dried.ink(colors),
            seed("frame", index),
            window,
        );
        blood::frame(
            area(
                x + 6.0,
                428.0 + 30.0 * index.min(1) as f32,
                width - 12.0,
                height - 12.0,
            ),
            px(1.0),
            arterial,
            seed("inner frame", index),
            window,
        );
    }
    let mut x = 340.0;
    for (index, across) in [10.0, 20.0, 34.0, 60.0, 96.0].into_iter().enumerate() {
        let ink = if index % 2 == 0 { arterial } else { venous };
        blood::splat(
            at(x + across / 2.0, 462.0),
            px(across),
            ink,
            seed("splat", index),
            window,
        );
        x += across + 14.0;
    }
    blood::smear(
        area(700.0, 422.0, 260.0, 16.0),
        Flow::Right,
        arterial,
        seed("lip", 0),
        window,
    );
    blood::drips(
        area(706.0, 432.0, 230.0, 74.0),
        Drips {
            amount: 0.8,
            time: DRIP_TIME,
        },
        arterial,
        seed("drip", 0),
        window,
    );
    for index in 0..6 {
        let y = 544.0 + 14.0 * index as f32;
        let ink = if index % 2 == 0 {
            arterial
        } else {
            Shade::Dried.ink(colors)
        };
        blood::stroke(
            at(LEFT, y),
            at(LEFT + 130.0, y),
            px(1.0 + index as f32),
            ink,
            seed("line", index),
            window,
        );
        blood::stroke(
            at(LEFT + 150.0 + 20.0 * index as f32, 660.0),
            at(LEFT + 180.0 + 20.0 * index as f32, 544.0),
            px(1.0 + 0.8 * index as f32),
            ink,
            seed("slope", index),
            window,
        );
    }
    for (index, width) in [1.5, 2.5, 4.0].into_iter().enumerate() {
        blood::curve(
            px(340.0) + page.left(),
            px(660.0) + page.left(),
            |x| {
                let along = f32::from(x - page.left() - px(340.0)) / 320.0;
                let wave = (along * (5.0 + index as f32 * 3.0)).sin() * (1.0 - along);
                page.top() + px(600.0 + 14.0 * index as f32 - 44.0 * wave)
            },
            px(width),
            if index == 1 { venous } else { arterial },
            seed("curve", index),
            window,
        );
    }
    for (index, radius) in [7.0, 12.0, 20.0, 32.0].into_iter().enumerate() {
        let center = at(716.0 + [0.0, 34.0, 82.0, 158.0][index], 590.0);
        let width = px(1.5 + 0.8 * index as f32);
        blood::ring(
            center,
            px(radius),
            width,
            Shade::Dried.ink(colors),
            seed("ring", index),
            window,
        );
        blood::arc(
            center,
            px(radius),
            2.4,
            5.4,
            width,
            arterial,
            seed("arc", index),
            window,
        );
    }
    blood::wet_fill(
        area(LEFT, 712.0, 200.0, 130.0),
        venous,
        seed("wet", 0),
        window,
    );
    blood::wet_fill(
        area(LEFT + 210.0, 712.0, 90.0, 130.0),
        arterial,
        seed("wet", 1),
        window,
    );
    blood::dried_fill(
        area(340.0, 712.0, 200.0, 130.0),
        Ink::from(colors.muted),
        seed("dry", 0),
        window,
    );
    blood::dried_fill(
        area(550.0, 712.0, 120.0, 130.0),
        Ink::from(colors.led_off),
        seed("dry", 1),
        window,
    );
    let stained = area(700.0, 712.0, 276.0, 130.0);
    blood::backdrop(stained, colors, seed("backdrop", 0), window);
}

/// The macOS platform only starts on the main thread and a window server, so
/// its text system is built directly.
fn text_system() -> Arc<dyn PlatformTextSystem> {
    #[cfg(target_os = "macos")]
    return Arc::new(gpui_apple::AppleTextSystem::new());
    #[cfg(not(target_os = "macos"))]
    return platform::current_platform(true).text_system();
}

fn main() -> Result<(), Box<dyn Error>> {
    let out = std::env::args()
        .nth(1)
        .ok_or("give the PNG file to write")?;
    let mut cx = HeadlessAppContext::with_platform(
        text_system(),
        Arc::new(studio_ui::Assets),
        platform::current_headless_renderer,
    );
    cx.update(|cx| {
        gpui::init(cx);
        studio_ui::init(cx);
    });
    let mut sheet: Option<RgbaImage> = None;
    let shown = ThemeChoice::ALL
        .into_iter()
        .filter(|choice| *choice != ThemeChoice::System);
    for (index, choice) in shown.enumerate() {
        cx.update(|cx| studio_ui::set_theme(choice, cx));
        let window = cx.open_window(size(px(WIDTH), px(HEIGHT)), |_, cx| cx.new(|_| Gallery))?;
        cx.simulate_window_scale_factor_change(window.into(), SCALE);
        cx.run_until_parked();
        let page = cx.capture_screenshot(window.into())?;
        let (width, height) = page.dimensions();
        let sheet = sheet.get_or_insert_with(|| RgbaImage::new(width * 2, height * 2));
        let index = index as u32;
        let (x, y) = (index % 2 * width, index / 2 * height);
        image::imageops::replace(sheet, &page, i64::from(x), i64::from(y));
    }
    sheet.ok_or("no theme to draw")?.save(&out)?;
    println!("wrote {out}");
    Ok(())
}
