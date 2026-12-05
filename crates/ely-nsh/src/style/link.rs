//! Link: words in running text that go somewhere, on NSH's link; Anchor and SkipLink are its aliases.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    tokens::{
        FONT_SANS, LABEL_TRACKING, LINE, SPACE_SMALL, Size, WEIGHT_BODY, WEIGHT_LABEL, focus_ring,
    },
};
use crate::{
    alias,
    headless::{
        intent::{concealed, shown},
        motion::QUICK_MS,
    },
};

/// The look of a [`Link`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LinkVariant {
    /// In the foreground with a hairline underline; the accent under the pointer.
    #[default]
    Default,
    /// Dimmed like body text; the underline appears under the pointer.
    Quiet,
    /// A jump to a section of this page: an uppercase label, no underline (Anchor).
    Anchor,
    /// Out of sight until the keyboard reaches it, then a framed label at the top left (SkipLink).
    Skip,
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
    let variant = props.variant.get_untracked();
    let label = matches!(variant, LinkVariant::Anchor | LinkVariant::Skip);
    let size = move || text_size(props.size.get()) - if label { 2.0 } else { 0.0 };
    let words = text(props.text)
        .font_family(FONT_SANS.family)
        .font_weight(if label { WEIGHT_LABEL } else { WEIGHT_BODY })
        .text_size(move || px(size()))
        .letter_spacing(move || px(if label { size() * LABEL_TRACKING } else { 0.0 }))
        .underline()
        .underline_offset(px(3.0))
        .text_decoration_thickness(px(1.0))
        .text_color(move || match variant {
            LinkVariant::Quiet | LinkVariant::Anchor => theme().muted_foreground,
            _ => theme().foreground,
        })
        .text_decoration_color(move || match variant {
            LinkVariant::Default => theme().border,
            _ => AdaptiveColor::TRANSPARENT,
        })
        .transition_colors()
        .duration(QUICK_MS)
        .group_hover(|s| {
            s.text_color(move || theme().primary)
                .text_decoration_color(move || theme().primary)
        });
    let words = if label { words.uppercase() } else { words };
    let link = touch_target(nsh_base::link())
        .href(move || Some(props.href.get()))
        .accessibility_label(move || Some(props.text.get()))
        .group()
        .rounded(px(2.0))
        .focus(focus_ring)
        .on_open(move |href: &SharedString| cx.emit(LinkEvent::Open(href.clone())))
        .child(words);
    if variant != LinkVariant::Skip {
        return link.into_element();
    }
    let face = link
        .justify_center()
        .px(SPACE_SMALL)
        .border(LINE)
        .border_color(move || theme().foreground)
        .bg(move || theme().background);
    concealed()
        .absolute()
        .top(SPACE_SMALL)
        .left(SPACE_SMALL)
        .focus_within(shown)
        .child(face)
        .into_element()
}

alias!(
    Link,
    LinkVariant::Anchor,
    #[doc = "A jump to a section of this page, as an uppercase label."]
    Anchor
);
alias!(
    Link,
    LinkVariant::Skip,
    #[doc = "A skip link: hidden until the keyboard reaches it, then shown framed at the top left."]
    SkipLink
);
