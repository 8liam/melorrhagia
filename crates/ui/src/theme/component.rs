//! The gpui-component palette, so buttons, menus, inputs and dialogs match the studio.

use gpui::component::theme::{Theme as ComponentTheme, ThemeColor};
use gpui::{Hsla, px};

use super::config::{
    ACTIVE_LIGHTNESS, DIALOG_CORNER, HOVER_LIGHTNESS, SELECTION_ALPHA, SHROUD_ALPHA, SURFACE_CORNER,
};
use super::types::ThemeColors;
use crate::HAND;

/// Overwrites the component colors, corners and fonts with studio tokens.
pub(super) fn apply(theme: &mut ComponentTheme, colors: &ThemeColors) {
    surfaces(&mut theme.colors, colors);
    buttons(&mut theme.colors, colors);
    lists(&mut theme.colors, colors);
    states(&mut theme.colors, colors);
    charts(&mut theme.colors, colors);
    theme.font_family = HAND.into();
    // Its digits share one width, which is what the mono font is used for.
    theme.mono_font_family = HAND.into();
    theme.radius = px(SURFACE_CORNER);
    theme.radius_lg = px(DIALOG_CORNER);
}

fn surfaces(theme: &mut ThemeColor, colors: &ThemeColors) {
    let panel = colors.panel;
    let header = colors.panel_header;
    let border = colors.border;
    let text = colors.text;
    let muted = colors.text_muted;
    theme.background = colors.background;
    theme.foreground = text;
    theme.border = border;
    theme.window_border = border;
    theme.input = colors.tool_bevel;
    theme.ring = colors.focus;
    theme.caret = text;
    theme.selection = colors.selection;
    theme.popover = panel;
    theme.popover_foreground = text;
    theme.muted = header;
    theme.muted_foreground = muted;
    theme.accent = colors.hover;
    theme.accent_foreground = text;
    theme.title_bar = colors.title_bar;
    theme.title_bar_border = border;
    theme.status_bar = header;
    theme.status_bar_border = border;
    theme.sidebar = panel;
    theme.sidebar_border = border;
    theme.sidebar_foreground = text;
    theme.tab_bar = header;
    theme.tab = header;
    theme.tab_foreground = muted;
    theme.tab_active = panel;
    theme.tab_active_foreground = text;
    theme.group_box = header;
    theme.group_box_foreground = text;
    theme.scrollbar_thumb = colors.tool_bevel;
    theme.scrollbar_thumb_hover = colors.text_muted;
    theme.scrollbar = colors.background.opacity(0.0);
    theme.tab_bar_segmented = colors.background;
    theme.sidebar_accent = colors.hover;
    theme.sidebar_accent_foreground = text;
    theme.sidebar_primary = colors.accent;
    theme.sidebar_primary_foreground = colors.accent_ink;
    theme.accordion = panel;
    theme.description_list_label = header;
    theme.description_list_label_foreground = muted;
    theme.skeleton = header;
    theme.overlay = colors.led_off.opacity(SHROUD_ALPHA);
    theme.link = colors.accent;
    theme.link_hover = colors.accent_hover;
    theme.link_active = colors.accent_active;
}

fn buttons(theme: &mut ThemeColor, colors: &ThemeColors) {
    let face = colors.tool_face;
    let hover = colors.hover;
    let text = colors.text;
    theme.button = face;
    theme.button_hover = hover;
    theme.button_active = colors.panel_header;
    theme.button_foreground = text;
    theme.secondary = face;
    theme.secondary_hover = hover;
    theme.secondary_active = colors.panel_header;
    theme.secondary_foreground = text;
    theme.button_secondary = face;
    theme.button_secondary_hover = hover;
    theme.button_secondary_active = colors.panel_header;
    theme.button_secondary_foreground = text;
    theme.primary = colors.accent;
    theme.primary_hover = colors.accent_hover;
    theme.primary_active = colors.accent_active;
    theme.primary_foreground = colors.accent_ink;
    theme.button_primary = theme.primary;
    theme.button_primary_hover = theme.primary_hover;
    theme.button_primary_active = theme.primary_active;
    theme.button_primary_foreground = theme.primary_foreground;
    theme.switch = face;
    theme.switch_thumb = colors.fader_cap;
    theme.slider_bar = colors.accent;
    theme.slider_thumb = colors.fader_cap;
    theme.progress_bar = colors.accent;
}

fn lists(theme: &mut ThemeColor, colors: &ThemeColors) {
    let panel = colors.panel;
    let header = colors.panel_header;
    let hover = colors.hover;
    let active = colors.selected;
    theme.list = panel;
    theme.list_even = panel;
    theme.list_head = header;
    theme.list_hover = hover;
    theme.list_active = active;
    theme.list_active_border = colors.accent;
    theme.table = panel;
    theme.table_even = panel;
    theme.table_head = header;
    theme.table_head_foreground = colors.text;
    theme.table_foot = header;
    theme.table_foot_foreground = colors.text;
    theme.list_highlight_foreground = colors.accent;
    theme.table_hover = hover;
    theme.table_active = active;
    theme.table_active_border = colors.accent;
    theme.table_row_border = colors.border;
}

/// A face, the same face hovered and pressed, and the ink on it.
struct State {
    face: Hsla,
    hover: Hsla,
    active: Hsla,
    ink: Hsla,
}

impl State {
    fn new(face: Hsla, colors: &ThemeColors) -> Self {
        let lit = |lightness: f32| Hsla {
            l: (face.l * lightness).min(1.0),
            ..face
        };
        Self {
            face,
            hover: lit(HOVER_LIGHTNESS),
            active: lit(ACTIVE_LIGHTNESS),
            ink: colors.ink_on(face),
        }
    }
}

fn states(theme: &mut ThemeColor, colors: &ThemeColors) {
    let danger = State::new(colors.record, colors);
    theme.danger = danger.face;
    theme.danger_hover = danger.hover;
    theme.danger_active = danger.active;
    theme.danger_foreground = danger.ink;
    theme.button_danger = danger.face;
    theme.button_danger_hover = danger.hover;
    theme.button_danger_active = danger.active;
    theme.button_danger_foreground = danger.ink;
    let success = State::new(colors.success, colors);
    theme.success = success.face;
    theme.success_hover = success.hover;
    theme.success_active = success.active;
    theme.success_foreground = success.ink;
    theme.button_success = success.face;
    theme.button_success_hover = success.hover;
    theme.button_success_active = success.active;
    theme.button_success_foreground = success.ink;
    let warning = State::new(colors.meter_mid, colors);
    theme.warning = warning.face;
    theme.warning_hover = warning.hover;
    theme.warning_active = warning.active;
    theme.warning_foreground = warning.ink;
    theme.button_warning = warning.face;
    theme.button_warning_hover = warning.hover;
    theme.button_warning_active = warning.active;
    theme.button_warning_foreground = warning.ink;
    let info = State::new(colors.fader_cap, colors);
    theme.info = info.face;
    theme.info_hover = info.hover;
    theme.info_active = info.active;
    theme.info_foreground = info.ink;
    theme.button_info = info.face;
    theme.button_info_hover = info.hover;
    theme.button_info_active = info.active;
    theme.button_info_foreground = info.ink;
    theme.drag_border = colors.accent;
    theme.drop_target = colors.accent.opacity(SELECTION_ALPHA);
}

/// The named colors keep their order in lightness, since they no longer differ
/// in hue.
fn charts(theme: &mut ThemeColor, colors: &ThemeColors) {
    theme.chart_1 = colors.accent;
    theme.chart_2 = colors.note;
    theme.chart_3 = colors.step_on_alt;
    theme.chart_4 = colors.clip_audio;
    theme.chart_5 = colors.muted;
    theme.chart_bullish = colors.meter_high;
    theme.chart_bearish = colors.meter_low;
    theme.chart_grid = colors.grid_bar;
    theme.red = colors.record;
    theme.red_light = colors.active;
    theme.green = colors.success;
    theme.green_light = colors.selected;
    theme.blue = colors.clip_audio;
    theme.blue_light = colors.hover;
    theme.yellow = colors.meter_mid;
    theme.yellow_light = colors.selected;
    theme.magenta = colors.aqua.accent;
    theme.magenta_light = colors.hover;
    theme.cyan = colors.fader_cap;
    theme.cyan_light = colors.selected;
}
