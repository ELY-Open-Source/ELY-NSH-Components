//! EmptyState: the title of what is missing and the one action that fills it.

use nsh_core::prelude::*;

use super::{
    button::button,
    tokens::{SPACE, SPACE_LARGE},
    typography::title,
};

/// The props of [`EmptyState`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyStateProps {
    /// What is missing.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The action's name; empty shows no action.
    #[prop(default)]
    pub action: Prop<SharedString>,
}

/// The events of an [`EmptyState`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmptyStateEvent {
    /// The action was pressed.
    Action,
}

/// Centered in the space it is given, the title above a framed action.
#[component]
pub fn EmptyState(props: EmptyStateProps, cx: Scope<EmptyStateEvent>) -> impl IntoElement {
    let has_action = move || !props.action.get().is_empty();
    view()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(SPACE)
        .py(SPACE_LARGE)
        .w_full()
        .child(title(props.title))
        .child(when(has_action, move || {
            button()
                .label(props.action)
                .on_press(move || cx.emit(EmptyStateEvent::Action))
        }))
}
