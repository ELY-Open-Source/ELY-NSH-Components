//! MenuItem: one row of a menu; a check mark when it holds a setting, its shortcut in mono at the right.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_height,
    glyph::{Glyph, paint},
    resolve,
    tokens::{FONT_MONO, FONT_SANS, RADIUS, Size, WEIGHT_BODY, focus_inset},
};
use crate::headless::motion::QUICK_MS;

/// The props of [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuItemProps {
    /// The words; also what screen readers call it.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The app's key for the same action, shown at the right in mono; the app binds it.
    #[prop(default)]
    pub shortcut: Prop<SharedString>,
    /// Checked or not, for an item that holds a setting; unset for an action.
    pub checked: Prop<Option<bool>>,
    /// Not chosen; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuItemEvent {
    /// It was chosen.
    Select,
}

/// Height, horizontal padding and text size of each step.
pub(super) fn metrics(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (28.0, 12.0, 12.0),
        Size::Default => (32.0, 12.0, 14.0),
        Size::Large => (40.0, 18.0, 16.0),
    }
}

/// NSH's menu item owns choosing, the menu roles, the checked state and closing its menu; this draws the row.
#[component]
pub fn MenuItem(props: MenuItemProps, cx: Scope<MenuItemEvent>) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    let checkable = move || props.checked.get().is_some();
    let on = move || props.checked.get() == Some(true);
    let mark = when(checkable, move || {
        canvas(move || paint(Glyph::Check, 16.0, resolve(theme().foreground)))
            .size(px(16.0))
            .opacity(move || if on() { 1.0_f32 } else { 0.0 })
            .transition_opacity()
            .duration(QUICK_MS)
    });
    let words = text(props.text)
        .flex_1()
        .font_family(FONT_SANS.family)
        .font_weight(WEIGHT_BODY)
        .text_size(move || px(metric().2))
        .text_color(move || theme().foreground);
    let keys = text(props.shortcut)
        .font_family(FONT_MONO.family)
        .text_size(move || px(metric().2 - 2.0))
        .text_color(move || theme().muted_foreground);
    nsh_base::menu_item()
        .checked(props.checked)
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.text.get()))
        .on_select(move || cx.emit(MenuItemEvent::Select))
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .h(move || px(touch_height(metric().0)))
        .min_w(move || px(touch_height(0.0)))
        .px(move || px(metric().1))
        .rounded(RADIUS)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.bg(move || theme().muted))
        .focus(|s| focus_inset(s.bg(move || theme().muted), theme().ring))
        .child(mark)
        .child(words)
        .child(keys)
}
