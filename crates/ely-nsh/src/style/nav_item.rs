//! NavItem: a row of a navigation list; the current page lights an LED and reads in the foreground.

use nsh_base::{LinkOpenWith, theme};
use nsh_core::prelude::*;

use super::{
    adapt::touch_height,
    tokens::{FONT_SANS, RADIUS, Size, WEIGHT_BODY, focus_ring},
};
use crate::headless::motion::QUICK_MS;

/// The props of [`NavItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavItemProps {
    /// The words; also what screen readers call it.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Where it goes; the app opens it.
    #[prop(default)]
    pub href: Prop<SharedString>,
    /// The page the user is on.
    #[prop(default)]
    pub current: Prop<bool>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`NavItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavItemEvent {
    /// It was pressed: `href`, for the app to open.
    #[args(href)]
    Open(SharedString),
}

/// Height, horizontal padding and text size of each step.
fn metrics(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (32.0, 12.0, 12.0),
        Size::Default => (40.0, 18.0, 14.0),
        Size::Large => (48.0, 24.0, 16.0),
    }
}

/// NSH's link owns the press, the focus stop, the link role and the current-page state; the app routes `href`.
#[component]
pub fn NavItem(props: NavItemProps, cx: Scope<NavItemEvent>) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    let on = move || props.current.get();
    let led = view()
        .size(px(6.0))
        .rounded(px(3.0))
        .bg(move || theme().primary)
        .opacity(move || if on() { 1.0_f32 } else { 0.0 })
        .transition_opacity()
        .duration(QUICK_MS)
        .accessibility_elements_hidden(true);
    let words = text(props.text)
        .font_family(FONT_SANS.family)
        .font_weight(WEIGHT_BODY)
        .text_size(move || px(metric().2))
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
    nsh_base::link()
        .href(move || Some(props.href.get()))
        .open_with(LinkOpenWith::App)
        .current(props.current)
        .accessibility_label(move || Some(props.text.get()))
        .on_open(move |href: &SharedString| cx.emit(NavItemEvent::Open(href.clone())))
        .group()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .h(move || px(touch_height(metric().0)))
        .px(move || px(metric().1))
        .rounded(RADIUS)
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.bg(move || theme().muted))
        .focus(focus_ring)
        .child(led)
        .child(words)
}
