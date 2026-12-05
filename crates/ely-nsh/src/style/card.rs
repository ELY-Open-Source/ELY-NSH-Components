//! Card: one 1 pt outlined region with an uppercase label; Panel drops the outline, Frame sets the label into the top line.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    stack::space,
    tokens::{LINE, RADIUS_LARGE, SPACE_SMALL, Size},
    typography::label,
};
use crate::alias;

/// The look of a [`Card`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardVariant {
    /// A 1 pt outline, 8 pt corners, the label above the content.
    #[default]
    Default,
    /// No outline: the label and content on the ground.
    Panel,
    /// A 1 pt outline with the label set into its top line.
    Frame,
}

/// The props of [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// The uppercase label; none shows no label.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CardVariant>,
    /// The padding: 12, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// What it holds.
    pub children: Prop<Children>,
}

/// A group named by its label for screen readers, so they still reach what is inside; the look is fixed when it is built.
#[component]
pub fn Card(props: CardProps) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let pad = move || space(props.size.get());
    let named = move || !props.label.get().is_empty();
    let region = view()
        .relative()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .p(pad);
    let region = match variant {
        CardVariant::Panel => region,
        _ => region
            .border(LINE)
            .border_color(move || theme().border)
            .rounded(RADIUS_LARGE),
    };
    match variant {
        CardVariant::Frame => region
            .child(when(named, move || {
                view()
                    .absolute()
                    .top(px(-6.0))
                    .left(move || pad() - px(4.0))
                    .px(px(4.0))
                    .bg(move || theme().background)
                    .child(label(props.label))
            }))
            .child(props.children),
        _ => region
            .child(when(named, move || label(props.label)))
            .child(props.children),
    }
}

alias!(
    Card,
    CardVariant::Panel,
    #[doc = "A labelled region with no outline."]
    Panel
);
alias!(
    Card,
    CardVariant::Frame,
    #[doc = "An outline with its label set into the top line."]
    Frame
);
