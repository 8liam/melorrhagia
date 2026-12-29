//! Renders every tool glyph and component icon to PNG sheets, without opening a
//! window: `cargo run -p studio-ui --example glyph_sheet -- <folder>`. Each one
//! is drawn at 15, 24 and 64 px, wet on black and dried on gauze, for a display
//! at 1x and at 2x.

#![allow(clippy::expect_used, reason = "developer tool")]

use std::path::PathBuf;
use std::sync::Arc;

use gpui::component::Icon;
use gpui::{
    AnyElement, AppContext as _, AssetSource as _, Context, HeadlessAppContext, Hsla, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Window, div, platform, px, rgb, size,
};
use studio_ui::{Assets, FlGlyph, FlIcon};

const SIZES: [f32; 3] = [15.0, 24.0, 64.0];
const SCALES: [f32; 2] = [1.0, 2.0];
/// Name, ink and ground of each sheet.
const INKS: [(&str, u32, u32); 2] = [("clot", 0xc1121f, 0x120606), ("gauze", 0x7a0c12, 0xefe6d8)];
const COLUMNS: usize = 10;
const CELL: (f32, f32) = (136.0, 92.0);
const GAP: f32 = 8.0;
const LABEL_SIZE: f32 = 10.0;

#[derive(Clone)]
enum Mark {
    Glyph(FlIcon),
    Icon(SharedString),
}

impl Mark {
    fn label(&self) -> String {
        match self {
            Self::Glyph(icon) => format!("{icon:?}"),
            Self::Icon(path) => path
                .trim_start_matches("icons/")
                .trim_end_matches(".svg")
                .to_owned(),
        }
    }

    fn draw(&self, side: f32, ink: Hsla) -> AnyElement {
        match self {
            Self::Glyph(icon) => FlGlyph::new(*icon)
                .size(px(side))
                .color(ink)
                .into_any_element(),
            Self::Icon(path) => Icon::empty()
                .path(path.clone())
                .size(px(side))
                .text_color(ink)
                .into_any_element(),
        }
    }
}

struct Sheet {
    marks: Vec<Mark>,
    ink: Hsla,
    ground: Hsla,
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let cells = self.marks.iter().map(|mark| {
            let sizes = SIZES.map(|side| mark.draw(side, self.ink));
            div()
                .w(px(CELL.0))
                .h(px(CELL.1))
                .p(px(GAP))
                .child(div().flex().items_center().gap(px(GAP)).children(sizes))
                .child(mark.label())
        });
        div()
            .size_full()
            .bg(self.ground)
            .text_color(self.ink)
            .text_size(px(LABEL_SIZE))
            .flex()
            .flex_wrap()
            .content_start()
            .children(cells)
    }
}

fn main() {
    let Some(folder) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("usage: glyph_sheet <folder>");
        std::process::exit(2);
    };
    std::fs::create_dir_all(&folder).expect("the folder is made");
    let mut cx = HeadlessAppContext::with_platform(
        platform::current_platform(true).text_system(),
        Arc::new(Assets),
        platform::current_headless_renderer,
    );
    cx.update(|cx| {
        gpui::init(cx);
        studio_ui::init(cx);
    });
    let glyphs = FlIcon::ALL.map(Mark::Glyph).to_vec();
    let icons = Assets
        .list("icons/")
        .expect("the icons are listed")
        .into_iter()
        .filter(|path| {
            let ours = Assets.load(path).ok().flatten();
            ours != gpui::assets::AllAssets.load(path).ok().flatten()
        })
        .map(Mark::Icon)
        .collect();
    for (set, marks) in [("glyphs", glyphs), ("icons", icons)] {
        let rows = marks.len().div_ceil(COLUMNS);
        let area = size(px(CELL.0 * COLUMNS as f32), px(CELL.1 * rows as f32));
        for (name, ink, ground) in INKS {
            for scale in SCALES {
                let sheet = Sheet {
                    marks: marks.clone(),
                    ink: rgb(ink).into(),
                    ground: rgb(ground).into(),
                };
                let window = cx
                    .open_window(area, |_, cx| cx.new(|_| sheet))
                    .expect("a headless window opens");
                cx.simulate_window_scale_factor_change(window.into(), scale);
                cx.run_until_parked();
                let shot = cx.capture_screenshot(window.into()).expect("it draws");
                let path = folder.join(format!("{set}-{name}@{scale}x.png"));
                shot.save(&path).expect("the picture is written");
                println!("{}", path.display());
                cx.update_window(window.into(), |_, window, _| window.remove_window())
                    .expect("the window closes");
            }
        }
    }
}
