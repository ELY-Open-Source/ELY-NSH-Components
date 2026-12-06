//! NavItem: a row of a navigation list, or an LED over an uppercase label in a rail or tab bar; the current page lights the LED and reads in the foreground.

use nsh_base::{LinkOpenWith, theme};
use nsh_core::prelude::*;

use super::{
    adapt::touch_height,
    tokens::{FONT_SANS, LABEL_TRACKING, RADIUS, Size, WEIGHT_BODY, WEIGHT_LABEL, focus_ring},
};
use crate::headless::motion::QUICK_MS;

/// The look of a [`NavItem`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NavItemVariant {
    /// The LED beside the words, in a row.
    #[default]
    Default,
    /// The LED over the words in small uppercase, centered: a rail or a tab bar.
    Stacked,
}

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
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<NavItemVariant>,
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
    let stacked = props.variant.get_untracked() == NavItemVariant::Stacked;
    let on = move || props.current.get();
    let led = view()
        .size(px(6.0))
        .rounded(px(3.0))
        .bg(move || theme().primary)
        .opacity(move || if on() { 1.0_f32 } else { 0.0 })
        .transition_opacity()
        .duration(QUICK_MS)
        .accessibility_elements_hidden(true);
    let words = text(props.text).font_family(FONT_SANS.family);
    let words = if stacked {
        words
            .font_weight(WEIGHT_LABEL)
            .uppercase()
            .text_size(move || px(metric().2 - 2.0))
            .letter_spacing(move || px((metric().2 - 2.0) * LABEL_TRACKING))
    } else {
        words
            .font_weight(WEIGHT_BODY)
            .text_size(move || px(metric().2))
    };
    let words = words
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
    let link = nsh_base::link()
        .href(move || Some(props.href.get()))
        .open_with(LinkOpenWith::App)
        .current(props.current)
        .accessibility_label(move || Some(props.text.get()))
        .on_open(move |href: &SharedString| cx.emit(NavItemEvent::Open(href.clone())))
        .group()
        .items_center()
        .rounded(RADIUS)
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.bg(move || theme().muted))
        .focus(focus_ring)
        .child(led)
        .child(words);
    if stacked {
        link.flex_col()
            .justify_center()
            .gap(px(8.0))
            .min_h(move || px(touch_height(metric().0 + 16.0)))
            .min_w(move || px(touch_height(0.0)))
            .px(move || px(metric().1 / 2.0))
            .py(px(8.0))
            .into_element()
    } else {
        link.flex_row()
            .gap(px(12.0))
            .h(move || px(touch_height(metric().0)))
            .px(move || px(metric().1))
            .into_element()
    }
}
