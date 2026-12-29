//! The theme and bleeding choices. They apply and save at once, without Apply.

use gpui::component::{WindowExt as _, notification::Notification, select::SelectEvent};
use gpui::{App, Context, Global, SharedString, Window};
use studio_core::{Bleeding, ThemeChoice};
use studio_project::ProjectError;
use studio_ui::blood::{BleedingStatus, bleeding, set_bleeding};
use studio_ui::{ThemeStatus, set_theme, theme_status};

use super::config::*;
use super::devices::make_choice;
use super::types::LookField;
use crate::components::workspace::types::Workspace;
use crate::utils::{save_bleeding, save_theme};

/// One choice of how the app looks.
struct Look<T: 'static> {
    all: &'static [T],
    label: fn(T) -> &'static str,
    current: fn(&App) -> T,
    show: fn(T, &mut App),
    save: fn(T) -> Result<(), ProjectError>,
    failed: &'static str,
}

const THEMES: Look<ThemeChoice> = Look {
    all: &ThemeChoice::ALL,
    label: theme_label,
    current: |cx| theme_status(cx).choice,
    show: set_theme,
    save: save_theme,
    failed: THEME_FAILED,
};

const BLEEDINGS: Look<Bleeding> = Look {
    all: &Bleeding::ALL,
    label: bleeding_label,
    current: bleeding,
    show: set_bleeding,
    save: save_bleeding,
    failed: BLEEDING_FAILED,
};

pub(super) fn theme_field(window: &mut Window, cx: &mut Context<Workspace>) -> LookField {
    look_field::<_, ThemeStatus>(THEMES, window, cx)
}

pub(super) fn bleeding_field(window: &mut Window, cx: &mut Context<Workspace>) -> LookField {
    look_field::<_, BleedingStatus>(BLEEDINGS, window, cx)
}

/// `G` is the global that changes with the look.
fn look_field<T: Copy + PartialEq, G: Global>(
    look: Look<T>,
    window: &mut Window,
    cx: &mut Context<Workspace>,
) -> LookField {
    let current = (look.current)(cx);
    let selected = look.all.iter().position(|one| *one == current);
    let labels = look.all.iter().map(|one| (look.label)(*one).into());
    let choice = make_choice(labels.collect(), selected.unwrap_or(0), window, cx);
    let picked = cx.subscribe_in(
        &choice,
        window,
        move |_, _, event: &SelectEvent<Vec<SharedString>>, window, cx| {
            let SelectEvent::Confirm(Some(label)) = event else {
                return;
            };
            let picked = look
                .all
                .iter()
                .find(|one| (look.label)(**one) == label.as_ref());
            let Some(picked) = picked else {
                return;
            };
            // Shown even when it cannot be saved.
            (look.show)(*picked, cx);
            if let Err(error) = (look.save)(*picked) {
                let text = format!("{} {error}", look.failed);
                window.push_notification(Notification::error(text), cx);
            }
        },
    );
    // It can also change over the control server.
    let shown = choice.clone();
    let changed = cx.observe_global_in::<G>(window, move |_, window, cx| {
        let label = SharedString::from((look.label)((look.current)(cx)));
        shown.update(cx, |choice, cx| {
            choice.set_selected_value(&label, window, cx);
        });
    });
    LookField {
        choice,
        _subscriptions: [picked, changed],
    }
}
