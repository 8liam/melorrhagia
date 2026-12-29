use gpui::component::theme::Theme as ComponentTheme;
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AppContext as _, Context, Entity, Hsla, IntoElement, ParentElement as _, Render,
    StyleRefinement, Styled as _, TestAppContext, Window, WindowAppearance, div,
};
use studio_core::{Rgb, ThemeChoice};

use super::age::aged_in;
use super::contrast::contrast;
use super::theme::{palette, resolve};
use super::{Theme, ThemeColors, follow_appearance, init, set_theme, theme, theme_status};

const SHOWN: [ThemeChoice; 4] = [
    ThemeChoice::Clot,
    ThemeChoice::Gauze,
    ThemeChoice::Flesh,
    ThemeChoice::Vein,
];
/// WCAG AA for body text.
const TEXT_CONTRAST: f32 = 4.5;
/// WCAG AA for lines and shapes.
const GRAPHIC_CONTRAST: f32 = 3.0;
/// The best two inks can do on a mid tone stays a little under AA.
const INK_CONTRAST: f32 = 3.5;

fn colors(choice: ThemeChoice) -> ThemeColors {
    Theme::new(palette(choice)).colors
}

#[test]
fn every_theme_keeps_its_text_readable() {
    for choice in SHOWN {
        let colors = colors(choice);
        let pairs: [(&str, Hsla, Hsla); 9] = [
            ("text on background", colors.text, colors.background),
            ("text on panel", colors.text, colors.panel),
            ("text_muted on panel", colors.text_muted, colors.panel),
            ("text on selected", colors.text, colors.selected),
            ("accent_ink on accent", colors.accent_ink, colors.accent),
            (
                "tool_active_glyph on active",
                colors.tool_active_glyph,
                colors.active,
            ),
            ("lcd", colors.lcd_digit, colors.lcd_face),
            ("pale field", colors.pale_field_ink, colors.pale_field),
            ("key label", colors.black_key, colors.white_key),
        ];
        for (name, ink, face) in pairs {
            let ratio = contrast(ink, face);
            assert!(ratio >= TEXT_CONTRAST, "{choice:?} {name}: {ratio:.2}");
        }
    }
}

/// Fails with every pair of the default theme under `minimum`.
fn assert_default_contrast(minimum: f32, pairs: &[(&str, Hsla, Hsla)]) {
    let short: Vec<String> = pairs
        .iter()
        .map(|(name, ink, face)| (name, contrast(*ink, *face)))
        .filter(|(_, ratio)| *ratio < minimum)
        .map(|(name, ratio)| format!("{name}: {ratio:.2}"))
        .collect();
    assert!(short.is_empty(), "under {minimum}: {short:?}");
}

#[test]
fn default_theme_text_reads_on_every_surface() {
    let c = colors(ThemeChoice::default());
    assert_default_contrast(
        TEXT_CONTRAST,
        &[
            ("text on panel header", c.text, c.panel_header),
            ("text on title bar", c.text, c.title_bar),
            ("text on tool face", c.text, c.tool_face),
            ("text on hover", c.text, c.hover),
            ("text on active", c.text, c.active),
            ("text on ruler", c.text, c.ruler),
            ("muted text on background", c.text_muted, c.background),
            ("muted text on panel header", c.text_muted, c.panel_header),
            ("muted text on title bar", c.text_muted, c.title_bar),
            ("muted text on tool face", c.text_muted, c.tool_face),
            ("muted text on hover", c.text_muted, c.hover),
            ("muted text on selected", c.text_muted, c.selected),
            ("muted text on ruler", c.text_muted, c.ruler),
            ("accent text on panel", c.accent, c.panel),
            ("accent text on selected", c.accent, c.selected),
            ("error text on panel", c.record, c.panel),
            ("success text on panel", c.success, c.panel),
            ("accent ink on hovered accent", c.accent_ink, c.accent_hover),
            (
                "accent ink on pressed accent",
                c.accent_ink,
                c.accent_active,
            ),
            ("active glyph on hover", c.tool_active_glyph, c.hover),
            ("name on audio clip", c.ink_on(c.clip_audio), c.clip_audio),
            (
                "name on pattern clip",
                c.ink_on(c.clip_pattern),
                c.clip_pattern,
            ),
        ],
    );
}

#[test]
fn default_theme_meters_and_lights_stand_out() {
    let c = colors(ThemeChoice::default());
    assert_default_contrast(
        GRAPHIC_CONTRAST,
        &[
            ("low meter on its groove", c.meter_low, c.led_off),
            ("mid meter on its groove", c.meter_mid, c.led_off),
            ("high meter on its groove", c.meter_high, c.led_off),
            ("low meter on background", c.meter_low, c.background),
            ("high meter on background", c.meter_high, c.background),
            ("clip light on the unlit one", c.meter_high, c.border),
            ("lit LED on the unlit one", c.led_on, c.led_off),
            ("lit LED on panel", c.led_on, c.panel),
            ("lit step on an unlit one", c.step_on, c.step_off),
            (
                "lit alt step on an unlit one",
                c.step_on_alt,
                c.step_off_alt,
            ),
            ("record on tool face", c.record, c.tool_face),
            ("fader cap on panel", c.fader_cap, c.panel),
            ("selected fader cap on panel", c.fader_cap_selected, c.panel),
            ("playhead on background", c.playhead, c.background),
            ("note on grid", c.note, c.grid_row),
            ("selected note on grid", c.note_selected, c.grid_row),
        ],
    );
}

#[test]
fn every_theme_shows_the_focus_line() {
    for choice in SHOWN {
        let c = colors(choice);
        for (name, surface) in [
            ("background", c.background),
            ("panel", c.panel),
            ("panel header", c.panel_header),
            ("title bar", c.title_bar),
            ("tool face", c.tool_face),
        ] {
            let ratio = contrast(c.focus, surface);
            assert!(ratio >= GRAPHIC_CONTRAST, "{choice:?} {name}: {ratio:.2}");
        }
    }
}

#[test]
fn palettes_are_distinct_and_lit_as_named() {
    for (index, choice) in SHOWN.into_iter().enumerate() {
        let colors = colors(choice);
        for other in &SHOWN[index + 1..] {
            assert_ne!(colors.background, self::colors(*other).background);
        }
        assert_eq!(palette(choice).light, choice == ThemeChoice::Gauze);
        assert_eq!(colors.background.l > colors.text.l, palette(choice).light);
        // Only the two overlays are translucent.
        assert!(colors.selection.a < 1.0 && colors.timeline_selection.a < 1.0);
    }
}

#[test]
fn ink_reads_on_any_project_color() {
    for choice in SHOWN {
        let colors = colors(choice);
        for gray in 0..=0xff_u32 {
            for color in [gray * 0x01_01_01, gray << 8, gray << 16, gray] {
                let face = Theme::project_color(Rgb(color));
                let ratio = contrast(colors.ink_on(face), face);
                assert!(ratio >= INK_CONTRAST, "{choice:?} #{color:06x}: {ratio:.2}");
            }
        }
    }
}

#[test]
fn only_system_follows_the_window_appearance() {
    let light = WindowAppearance::Light;
    let dark = WindowAppearance::VibrantDark;
    assert_eq!(resolve(ThemeChoice::System, light), ThemeChoice::Gauze);
    assert_eq!(resolve(ThemeChoice::System, dark), ThemeChoice::Clot);
    for choice in SHOWN {
        assert_eq!(resolve(choice, light), choice);
        assert_eq!(resolve(choice, dark), choice);
    }
}

#[gpui::test]
fn switching_updates_the_studio_and_component_themes(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        init(cx);
        assert_eq!(theme_status(cx).choice, ThemeChoice::Clot);
        for choice in SHOWN {
            set_theme(choice, cx);
            let wanted = colors(choice);
            assert_eq!(theme_status(cx).shown, choice);
            assert_eq!(theme(cx).colors.panel, wanted.panel);
            let component = ComponentTheme::global(cx);
            assert_eq!(component.colors.background, wanted.background);
            assert_eq!(component.colors.popover, wanted.panel);
            assert_eq!(component.is_dark(), choice != ThemeChoice::Gauze);
        }
        follow_appearance(WindowAppearance::Light, cx);
        assert_eq!(theme_status(cx).shown, ThemeChoice::Vein);
        set_theme(ThemeChoice::System, cx);
        for (appearance, shown) in [
            (WindowAppearance::Dark, ThemeChoice::Clot),
            (WindowAppearance::Light, ThemeChoice::Gauze),
        ] {
            follow_appearance(appearance, cx);
            assert_eq!(theme_status(cx).shown, shown);
            assert_eq!(theme_status(cx).choice, ThemeChoice::System);
            assert_eq!(theme(cx).colors.panel, colors(shown).panel);
        }
    });
}

struct Leaf {
    painted: Rc<Cell<(usize, Option<Hsla>)>>,
}

impl Render for Leaf {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (count, _) = self.painted.get();
        self.painted.set((count + 1, Some(theme(cx).colors.panel)));
        div().size_full()
    }
}

/// Shows its leaf through `cached`, as the editors, rack and mixer do.
struct Page {
    leaf: Entity<Leaf>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            self.leaf
                .clone()
                .cached(StyleRefinement::default().size_full()),
        )
    }
}

#[gpui::test]
fn switching_repaints_cached_views_in_every_window(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        init(cx);
    });
    let windows: [Rc<Cell<_>>; 2] = Default::default();
    for painted in &windows {
        let painted = painted.clone();
        cx.add_window(|_, cx| Page {
            leaf: cx.new(|_| Leaf { painted }),
        });
    }
    cx.run_until_parked();
    // Clot to Vein keeps the component mode, so nothing else forces a frame.
    for choice in [ThemeChoice::Vein, ThemeChoice::Clot, ThemeChoice::Gauze] {
        let before = windows.each_ref().map(|painted| painted.get().0);
        cx.update(|cx| set_theme(choice, cx));
        cx.run_until_parked();
        for (painted, before) in windows.iter().zip(before) {
            let (count, panel) = painted.get();
            assert!(count > before, "{choice:?}");
            assert_eq!(panel, Some(colors(choice).panel), "{choice:?}");
        }
    }
}

#[test]
fn pictures_draw_in_inks_that_read_on_their_background() {
    for choice in SHOWN {
        let colors = colors(choice);
        let pictures = colors.for_pictures();
        for (name, ink) in [("accent", pictures.accent), ("playhead", pictures.playhead)] {
            let ratio = contrast(ink, pictures.background);
            assert!(ratio >= GRAPHIC_CONTRAST, "{choice:?} {name}: {ratio:.2}");
        }
        if contrast(colors.accent, colors.background) >= GRAPHIC_CONTRAST {
            assert_eq!(pictures.accent, colors.accent, "{choice:?} kept its accent");
        }
    }
}

#[test]
fn an_accented_editor_reads_in_every_theme() {
    for choice in SHOWN {
        let plain = colors(choice);
        let colors = plain.with_accent(plain.aqua);
        assert_eq!(colors.accent, plain.aqua.accent, "{choice:?}");
        assert_eq!(colors.meter_high, plain.meter_high, "{choice:?}");
        let pairs = [
            ("text on background", colors.text, colors.background),
            ("text on panel", colors.text, colors.panel),
            ("text on step_off", colors.text, colors.step_off),
            ("text_muted on panel", colors.text_muted, colors.panel),
            ("accent_ink on accent", colors.accent_ink, colors.accent),
        ];
        for (name, ink, face) in pairs {
            let ratio = contrast(ink, face);
            assert!(ratio >= TEXT_CONTRAST, "{choice:?} {name}: {ratio:.2}");
        }
        for face in [colors.background, colors.panel, colors.panel_header] {
            let ratio = contrast(colors.accent, face);
            assert!(ratio >= GRAPHIC_CONTRAST, "{choice:?} accent: {ratio:.2}");
        }
    }
}

/// Whether a color is blood, or so close to gray that no hue shows. The edges
/// of the band have room for rounding to 8 bits.
fn is_blood(color: Hsla) -> bool {
    let degrees = color.h * 360.0;
    let chroma = color.s * (1.0 - (2.0 * color.l - 1.0).abs());
    !(20.5..=339.5).contains(&degrees) || chroma < 0.012
}

#[test]
fn every_palette_color_is_blood() {
    let source = include_str!("config.rs");
    let mut seen = 0;
    for (at, _) in source.match_indices("0x") {
        let digits = &source[at + 2..at + 8];
        let color = u32::from_str_radix(digits, 16).unwrap();
        let shown: Hsla = gpui::rgb(color).into();
        assert!(is_blood(shown), "#{digits}: {shown:?}");
        seen += 1;
    }
    assert!(seen > 200, "found {seen} colors");
}

#[gpui::test]
fn every_component_color_is_blood(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        init(cx);
        for choice in SHOWN {
            set_theme(choice, cx);
            let all = serde_json::to_value(ComponentTheme::global(cx).colors).unwrap();
            let all = all.as_object().unwrap();
            assert!(all.len() > 100, "found {} colors", all.len());
            for (name, color) in all {
                let color: Hsla = serde_json::from_value(color.clone()).unwrap();
                assert!(is_blood(color), "{choice:?} {name}: {color:?}");
            }
        }
    });
}

/// CIE L*a*b* under D65, where a distance of about 2.3 is just visible.
fn lab(color: Hsla) -> [f32; 3] {
    let rgb: gpui::Rgba = color.into();
    let [r, g, b] = [rgb.r, rgb.g, rgb.b].map(|channel| {
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    let [x, y, z] = [
        (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505,
        0.2126 * r + 0.7152 * g + 0.0722 * b,
        (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089,
    ]
    .map(|value| {
        if value > 0.008_856 {
            value.cbrt()
        } else {
            7.787 * value + 16.0 / 116.0
        }
    });
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// The two colors of `shown` that look most alike, and how far apart they are.
fn closest(shown: &[Hsla]) -> (f32, usize, usize) {
    let labs: Vec<_> = shown.iter().map(|color| lab(*color)).collect();
    let mut least = (f32::INFINITY, 0, 0);
    for (index, one) in labs.iter().enumerate() {
        for (other, two) in labs.iter().enumerate().skip(index + 1) {
            let apart = (0..3)
                .map(|axis| (one[axis] - two[axis]).powi(2))
                .sum::<f32>()
                .sqrt();
            if apart < least.0 {
                least = (apart, index, other);
            }
        }
    }
    least
}

/// Least distance between two project colors that were stored apart.
const CLOSEST: f32 = 4.0;

#[test]
fn sixteen_hues_stay_sixteen_colors() {
    for choice in SHOWN {
        let light = palette(choice).blood;
        for (saturation, lightness) in [(0.45, 0.35), (0.45, 0.5), (0.7, 0.5), (0.7, 0.65)] {
            let shown: Vec<Hsla> = (0..16)
                .map(|step| gpui::hsla(step as f32 / 16.0, saturation, lightness, 1.0))
                .map(|color| aged_in(color, light))
                .collect();
            let (apart, one, two) = closest(&shown);
            assert!(
                apart >= CLOSEST,
                "{choice:?}: {one} and {two} at {saturation}, {lightness}: {apart:.1}"
            );
        }
    }
}

/// Every color under `value`, each once.
fn stored_colors(value: &serde_json::Value, found: &mut Vec<Rgb>) {
    match value {
        serde_json::Value::Object(fields) => {
            if let Some(color) = fields.get("color")
                && let Ok(color) = serde_json::from_value::<Rgb>(color.clone())
                && !found.contains(&color)
            {
                found.push(color);
            }
            fields
                .values()
                .for_each(|field| stored_colors(field, found));
        }
        serde_json::Value::Array(items) => {
            items.iter().for_each(|item| stored_colors(item, found));
        }
        _ => {}
    }
}

#[test]
fn the_tracks_of_the_demo_projects_stay_apart() {
    let demos = [
        include_str!("../../../../assets/demo/black-ice.osp"),
        include_str!("../../../../assets/demo/night-drive.osp"),
    ];
    for choice in SHOWN {
        let light = palette(choice).blood;
        for demo in demos {
            let mut stored = Vec::new();
            stored_colors(&serde_json::from_str(demo).unwrap(), &mut stored);
            assert!(stored.len() >= 11, "found {} colors", stored.len());
            let shown: Vec<Hsla> = stored
                .iter()
                .map(|color| aged_in(gpui::rgb(color.0).into(), light))
                .collect();
            let (apart, one, two) = closest(&shown);
            assert!(
                apart >= CLOSEST,
                "{choice:?}: {:?} and {:?} are {apart:.1} apart",
                stored[one],
                stored[two]
            );
        }
    }
}

#[test]
fn no_project_color_is_pink() {
    for choice in SHOWN {
        let light = palette(choice).blood;
        for hue in 0..72 {
            for lightness in [0.0, 0.3, 0.6, 0.75, 0.9, 1.0] {
                let stored = gpui::hsla(hue as f32 / 72.0, 0.7, lightness, 1.0);
                let shown = aged_in(stored, light);
                let degrees = shown.h * 360.0;
                let serum = (1.0..=20.5).contains(&degrees) && stored.h == shown.h;
                let top = if serum { light.serum } else { light.arterial };
                assert!(
                    (light.floor - 1e-3..=top + 1e-3).contains(&shown.l),
                    "{choice:?} {stored:?} shows as {shown:?}"
                );
            }
        }
    }
}

#[test]
fn every_project_color_shows_as_blood() {
    let levels = (0..=0xff_u32).step_by(15);
    for red in levels.clone() {
        for green in levels.clone() {
            for blue in levels.clone() {
                let color = red << 16 | green << 8 | blue;
                let shown = Theme::project_color(Rgb(color));
                assert!(is_blood(shown), "#{color:06x}: {shown:?}");
            }
        }
    }
}

#[test]
fn the_offered_swatches_show_as_themselves() {
    for (name, color) in crate::blood::BLOOD_SWATCHES {
        let own: Hsla = gpui::rgb(color.0).into();
        assert_eq!(Theme::project_color(color), own, "{name}");
    }
    for choice in SHOWN {
        let light = palette(choice).blood;
        let shown = crate::blood::BLOOD_SWATCHES
            .map(|(_, color)| aged_in(gpui::rgb(color.0).into(), light));
        let (apart, one, two) = closest(&shown);
        assert!(apart >= CLOSEST, "{choice:?}: {one} and {two}: {apart:.1}");
    }
}
