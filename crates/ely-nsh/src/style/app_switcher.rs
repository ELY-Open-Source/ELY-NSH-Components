//! AppSwitcher: the apps as square tiles with a mono code over the name; the arrows move between them, the current one framed in the accent.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    tokens::{LINE, RADIUS_LARGE, Size, focus_ring},
    typography::{label, value},
};
use crate::{copy, headless::motion::QUICK_MS};

/// One app of an [`AppSwitcher`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppItem {
    /// What a choice reports and `value` names.
    pub id: SharedString,
    /// Its name; also what screen readers say.
    pub label: SharedString,
}

/// The tile's code: the name's first two letters, uppercased.
pub fn code(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

/// Tile side per step.
fn side(size: Size) -> f32 {
    match size {
        Size::Small => 72.0,
        Size::Default => 96.0,
        Size::Large => 120.0,
    }
}

/// The props of [`AppSwitcher`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppSwitcherProps {
    /// What screen readers call it; empty: the library's name.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The apps, in order.
    #[prop(default)]
    pub items: Prop<Vec<AppItem>>,
    /// The current app's `id`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of [`AppSwitcher`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppSwitcherEvent {
    /// An app was chosen: its `id`.
    Select(SharedString),
}

/// One stop of Tab whose arrows move between the tiles; Return or a press chooses.
#[component]
pub fn AppSwitcher(props: AppSwitcherProps, cx: Scope<AppSwitcherEvent>) -> impl IntoElement {
    let tile = move |app: ReadSignal<AppItem>, _| {
        let on = move || app.with(|a| a.id == props.value.get());
        nsh_base::button()
            .accessibility_label(move || Some(app.get().label))
            .on_press(move || cx.emit(AppSwitcherEvent::Select(app.get_untracked().id)))
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .size(move || px(side(props.size.get())))
            .rounded(RADIUS_LARGE)
            .border(LINE)
            .border_color(move || {
                if on() {
                    theme().primary
                } else {
                    theme().border
                }
            })
            .bg(move || {
                if on() {
                    theme().muted
                } else {
                    theme().background
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .child(value(move || SharedString::from(code(&app.get().label))).text_size(px(20.0)))
            .child(label(move || app.get().label))
    };
    nsh_base::toolbar()
        .accessibility_label(move || {
            let l = props.label.get();
            Some(if l.is_empty() {
                SharedString::from(copy::SWITCHER_LABEL)
            } else {
                l
            })
        })
        .flex_row()
        .flex_wrap()
        .gap(px(12.0))
        .child(each(move || props.items.get(), |a| a.id.clone(), tile))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_codes_the_first_two_letters() {
        assert_eq!(code("mixer"), "MI");
        assert_eq!(code("8-bit"), "8B");
        assert_eq!(code(""), "");
    }

    #[test]
    fn tiles_sit_on_the_grid_and_meet_the_touch_floor() {
        for size in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(side(size) % 4.0, 0.0);
            assert!(side(size) >= 44.0);
        }
    }
}
