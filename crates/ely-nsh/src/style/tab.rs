//! Tab: one tab of a tab list; the selected tab reads in the foreground over an accent hairline.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_height,
    tokens::{FONT_SANS, LABEL_TRACKING, LINE, Size, WEIGHT_LABEL, focus_inset},
};
use crate::headless::motion::QUICK_MS;

/// The props of [`Tab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    /// The words; also what screen readers call it.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The current tab of its list.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`Tab`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabEvent {
    /// It was pressed, or the list's arrow keys moved to it.
    Press,
}

/// Height, horizontal padding and label size of each step.
fn metrics(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (32.0, 12.0, 10.0),
        Size::Default => (40.0, 18.0, 12.0),
        Size::Large => (48.0, 24.0, 14.0),
    }
}

/// NSH's tab owns the press, the tab role, its selected state and the list's arrow keys; this draws its label and hairline.
#[component]
pub fn Tab(props: TabProps, cx: Scope<TabEvent>) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    let on = move || props.selected.get();
    let caption = text(props.text)
        .font_family(FONT_SANS.family)
        .font_weight(WEIGHT_LABEL)
        .uppercase()
        .truncate()
        .min_w(px(0.0))
        .text_size(move || px(metric().2))
        .letter_spacing(move || px(metric().2 * LABEL_TRACKING))
        .text_color(move || {
            if on() {
                theme().foreground
            } else {
                theme().muted_foreground
            }
        })
        .transition_colors()
        .duration(QUICK_MS)
        .group_hover(|s| s.text_color(move || theme().foreground));
    let hairline = view()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(LINE)
        .bg(move || theme().primary)
        .opacity(move || if on() { 1.0_f32 } else { 0.0 })
        .transition_opacity()
        .duration(QUICK_MS)
        .accessibility_elements_hidden(true);
    nsh_base::tab()
        .selected(props.selected)
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.text.get()))
        .on_press(move || cx.emit(TabEvent::Press))
        .group()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .h(move || px(touch_height(metric().0)))
        .min_w(move || px(touch_height(0.0)))
        .px(move || px(metric().1))
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .focus(|s| focus_inset(s, theme().ring))
        .child(caption)
        .child(hairline)
}
