//! Stack: children in a column one gap apart; Row, Center and Box are its other looks.

use nsh_core::prelude::*;

use super::tokens::{SPACE, SPACE_LARGE, SPACE_SMALL, Size};
use crate::alias;

/// The look of a [`Stack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StackVariant {
    /// A column.
    #[default]
    Column,
    /// A row, centered across.
    Row,
    /// One column centered both ways in the space it fills.
    Center,
    /// A column padded by the gap on every side.
    Box,
}

/// The props of [`Stack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StackProps {
    /// The look.
    #[prop(default)]
    pub variant: Prop<StackVariant>,
    /// The gap: 12, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// What it lays out.
    pub children: Prop<Children>,
}

/// The library's spacing step of a size: 12, 24 or 36 pt (1.5 times a regular page).
pub fn space(size: Size) -> Points {
    match size {
        Size::Small => SPACE_SMALL,
        Size::Default => SPACE,
        Size::Large => SPACE_LARGE,
    }
}

/// A flex view whose direction, alignment and padding follow the look.
#[component]
pub fn Stack(props: StackProps) -> impl IntoElement {
    let variant = move || props.variant.get();
    let gap = move || space(props.size.get());
    view()
        .gap(gap)
        .style_with(move |s| match variant() {
            StackVariant::Column => s.flex_col(),
            StackVariant::Row => s.flex_row().items_center(),
            StackVariant::Center => s.flex_col().flex_1().items_center().justify_center(),
            StackVariant::Box => s.flex_col().p(gap()),
        })
        .child(props.children)
}

alias!(
    Stack,
    StackVariant::Column,
    #[doc = "A column one gap apart."]
    VStack
);
alias!(
    Stack,
    StackVariant::Row,
    #[doc = "A row one gap apart, centered across."]
    HStack
);
alias!(
    Stack,
    StackVariant::Center,
    #[doc = "Its children centered both ways."]
    Center
);
alias!(
    Stack,
    StackVariant::Box,
    #[doc = "A column padded by the gap."]
    Box
);
