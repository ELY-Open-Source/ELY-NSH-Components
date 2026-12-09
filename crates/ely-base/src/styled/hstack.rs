//! 0099 HStack: children in a row, spaced on the 8 pt grid.

use nsh_core::prelude::*;

use crate::{Size, tokens::space};

/// The props of [`HStack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HStackProps {
    /// The gap between children: 8 pt, 4 pt small, 16 pt large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The children.
    pub children: Prop<Children>,
}

/// Children in a row, centered across it.
#[component]
pub fn HStack(props: HStackProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(move || match props.size.get() {
            Size::Small => space::S1,
            Size::Default => space::S2,
            Size::Large => space::S4,
        })
        .child(props.children)
}
