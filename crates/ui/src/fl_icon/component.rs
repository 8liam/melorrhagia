//! Glyph element.

use gpui::{App, IntoElement, RenderOnce, Styled as _, Window, canvas, px};

use super::{config::DEFAULT_SIZE, paint::paint_sprite, types::FlGlyph};
use crate::theme::theme;

impl RenderOnce for FlGlyph {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(theme(cx).colors.text);
        let icon = self.icon;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| paint_sprite(icon, bounds, color, window, cx),
        )
        .size(self.size.unwrap_or(px(DEFAULT_SIZE)))
        .flex_shrink_0()
    }
}
