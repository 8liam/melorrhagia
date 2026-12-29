//! Toolbar buttons: action buttons, faded placeholders and the record button.

use gpui::{Action, App, Div, IntoElement, ParentElement as _, SharedString, Styled as _, div};
use studio_state::actions::ToggleRecord;

use studio_ui::blood::{BloodExt as _, Seed};
use studio_ui::{FlIcon, ToolButton, theme};

use crate::stain::{clot, film, glass};

use super::config::{ButtonSpec, RECORD_HINT, RECORD_ID, UNAVAILABLE};

/// A face button that dispatches `action`.
pub(crate) fn action_button(
    spec: ButtonSpec,
    active: bool,
    action: impl Action + Clone + 'static,
) -> ToolButton {
    let (id, icon, label) = spec;
    ToolButton::new(id, icon, active)
        .tip(label.into())
        .shortcut(std::rc::Rc::new(action.clone()))
        .on_click(move |_, window, cx| window.dispatch_action(action.boxed_clone(), cx))
}

/// The dried film that holds the controls called `name`.
pub(crate) fn held(name: &str, cx: &App) -> Div {
    div()
        .relative()
        .flex_shrink_0()
        .blood_pool(film(&theme(cx).colors), Seed::of(name))
}

/// The dark glass behind the digits or the meter called `name`.
pub(crate) fn glassy(name: &str, cx: &App) -> Div {
    div()
        .relative()
        .flex_shrink_0()
        .blood_pool(glass(&theme(cx).colors), Seed::of(name))
}

/// The wet clot under a control called `name` that opens a list.
pub(crate) fn clotted(name: &str, cx: &App) -> Div {
    div()
        .relative()
        .flex_shrink_0()
        .blood_pool(clot(&theme(cx).colors), Seed::of(name))
}

/// A faded, inert button for a feature Melorrhagia lacks.
pub(crate) fn unavailable(spec: ButtonSpec) -> ToolButton {
    let (id, icon, label) = spec;
    ToolButton::new(id, icon, false)
        .disabled(true)
        .tip(unavailable_hint(label))
}

/// `label: Not available yet`.
fn unavailable_hint(label: &str) -> SharedString {
    format!("{label}: {UNAVAILABLE}").into()
}

/// Red dot on a tool face. Lit orange while armed.
pub(crate) fn record_button(armed: bool, cx: &App) -> ToolButton {
    ToolButton::new(RECORD_ID, FlIcon::Record, armed)
        .glyph_color(theme(cx).colors.record)
        .tip(RECORD_HINT.into())
        .shortcut(std::rc::Rc::new(ToggleRecord))
        .on_click(|_, window, cx| window.dispatch_action(Box::new(ToggleRecord), cx))
}
