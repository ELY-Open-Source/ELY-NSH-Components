//! ButtonGroup: related buttons in a row or column; arrow keys move between them, one Tab stop for the group. Toolbar sets them in a full-width bar over a hairline.

use nsh_base::theme;
use nsh_core::{geometry::Axis, prelude::*};

use super::tokens::{GRID, LINE, SPACE, SPACE_SMALL};
use crate::alias;

/// The look of a [`ButtonGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonGroupVariant {
    /// Buttons apart by the small spacing.
    #[default]
    Default,
    /// Buttons one grid step apart, read as one control.
    Tight,
    /// A full-width bar of buttons over a hairline (Toolbar).
    Toolbar,
}

/// The direction a [`ButtonGroup`] runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupAxis {
    #[default]
    Horizontal,
    Vertical,
}

/// The props of [`ButtonGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonGroupProps {
    /// What screen readers call the group.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The direction the buttons run, and the arrow keys that move along them; read when it is made.
    #[prop(default)]
    pub axis: Prop<GroupAxis>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ButtonGroupVariant>,
    /// Every button inside is disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The buttons.
    pub children: Prop<Children>,
}

fn gap(variant: ButtonGroupVariant) -> Points {
    match variant {
        ButtonGroupVariant::Default => SPACE_SMALL,
        ButtonGroupVariant::Tight => GRID,
        ButtonGroupVariant::Toolbar => px(8.0),
    }
}

/// A group of buttons: one stop of the keyboard focus whose arrow keys move between them.
#[component]
pub fn ButtonGroup(props: ButtonGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let vertical = props.axis.get_untracked() == GroupAxis::Vertical;
    nsh_base::toolbar()
        .axis(if vertical {
            Axis::Vertical
        } else {
            Axis::Horizontal
        })
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .when(!vertical, |bar| bar.items_center())
        .gap(move || gap(props.variant.get()))
        .when(
            props.variant.get_untracked() == ButtonGroupVariant::Toolbar,
            |bar| {
                bar.w_full()
                    .px(SPACE)
                    .py(px(8.0))
                    .border_b(LINE)
                    .border_color(move || theme().border)
            },
        )
        .child(props.children)
}

alias!(
    ButtonGroup,
    ButtonGroupVariant::Toolbar,
    #[doc = "A bar of actions over a hairline; the arrow keys move between them."]
    Toolbar
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_sit_on_the_grid() {
        for variant in [
            ButtonGroupVariant::Default,
            ButtonGroupVariant::Tight,
            ButtonGroupVariant::Toolbar,
        ] {
            assert_eq!(gap(variant).0 % GRID.0, 0.0);
        }
    }
}
