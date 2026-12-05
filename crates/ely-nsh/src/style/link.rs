//! Link: words in running text that go somewhere, on NSH's link.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    tokens::{FONT_SANS, Size, WEIGHT_BODY, focus_ring},
};
use crate::headless::motion::QUICK_MS;

/// The look of a [`Link`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LinkVariant {
    /// In the foreground with a hairline underline; the accent under the pointer.
    #[default]
    Default,
    /// Dimmed like body text; the underline appears under the pointer.
    Quiet,
}

/// The props of [`Link`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LinkProps {
    /// The words; also what screen readers call it.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Where it goes; the system opens it.
    #[prop(default)]
    pub href: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LinkVariant>,
    /// Small, default or large text.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`Link`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LinkEvent {
    /// It opened `href`.
    #[args(href)]
    Open(SharedString),
}

fn text_size(size: Size) -> f32 {
    match size {
        Size::Small => 12.0,
        Size::Default => 14.0,
        Size::Large => 16.0,
    }
}

/// NSH's link owns the press, Return and Space, the focus stop and the link role; this sets its words, look and its 44 pt target off desktop.
#[component]
pub fn Link(props: LinkProps, cx: Scope<LinkEvent>) -> impl IntoElement {
    let quiet = props.variant.get_untracked() == LinkVariant::Quiet;
    let words = text(props.text)
        .font_family(FONT_SANS.family)
        .font_weight(WEIGHT_BODY)
        .text_size(move || px(text_size(props.size.get())))
        .underline()
        .underline_offset(px(3.0))
        .text_decoration_thickness(px(1.0))
        .text_color(move || {
            if quiet {
                theme().muted_foreground
            } else {
                theme().foreground
            }
        })
        .text_decoration_color(move || {
            if quiet {
                AdaptiveColor::TRANSPARENT
            } else {
                theme().border
            }
        })
        .transition_colors()
        .duration(QUICK_MS)
        .group_hover(|s| {
            s.text_color(move || theme().primary)
                .text_decoration_color(move || theme().primary)
        });
    touch_target(nsh_base::link())
        .href(move || Some(props.href.get()))
        .accessibility_label(move || Some(props.text.get()))
        .group()
        .rounded(px(2.0))
        .focus(focus_ring)
        .on_open(move |href: &SharedString| cx.emit(LinkEvent::Open(href.clone())))
        .child(words)
}
