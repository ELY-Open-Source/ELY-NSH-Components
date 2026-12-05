//! Spacer: room that grows to push its neighbours apart; Divider is its hairline look.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    stack::space,
    tokens::{LINE, Size},
};
use crate::alias;

/// The look of a [`Spacer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpacerVariant {
    /// Empty room, at least one gap, growing to fill.
    #[default]
    Default,
    /// A 1 pt line across, one gap of room on each side.
    Line,
    /// A 1 pt line down, one gap of room on each side.
    Vertical,
}

/// The props of [`Spacer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpacerProps {
    /// The look.
    #[prop(default)]
    pub variant: Prop<SpacerVariant>,
    /// The room: 12, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Decorative: screen readers skip it.
#[component]
pub fn Spacer(props: SpacerProps) -> impl IntoElement {
    let variant = move || props.variant.get();
    let room = move || space(props.size.get());
    view()
        .accessibility_elements_hidden(true)
        .flex_none()
        .style_with(move |s| match variant() {
            SpacerVariant::Default => s.flex_1().min_w(room()).min_h(room()),
            SpacerVariant::Line => s.self_stretch().h(LINE).my(room()).bg(theme().border),
            SpacerVariant::Vertical => s.self_stretch().w(LINE).mx(room()).bg(theme().border),
        })
}

alias!(
    Spacer,
    SpacerVariant::Line,
    #[doc = "A 1 pt hairline with room on each side."]
    Divider
);
