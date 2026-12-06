//! InlineConfirm: a button that asks in its own place before it acts.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    tokens::{SPACE_SMALL, Size},
    typography::body,
};
use crate::copy;

/// The props of [`InlineConfirm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InlineConfirmProps {
    /// The action's words.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The button's height: small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Shown dimmed and inert.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of an [`InlineConfirm`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InlineConfirmEvent {
    /// Yes was pressed.
    Confirm,
}

/// A press turns the button into the question with Yes and No; No or Escape puts the button back.
#[component]
pub fn InlineConfirm(props: InlineConfirmProps, cx: Scope<InlineConfirmEvent>) -> impl IntoElement {
    let asking = signal(false);
    effect(move || {
        if props.disabled.get() {
            asking.set(false);
        }
    });
    view()
        .flex_row()
        .items_center()
        .child(when(
            move || !asking.get(),
            move || {
                button()
                    .label(props.label)
                    .size(props.size)
                    .disabled(props.disabled)
                    .on_press(move || asking.set(true))
            },
        ))
        .child(when(asking, move || {
            on_key("escape", move |_| asking.set(false));
            view()
                .flex_row()
                .items_center()
                .gap(SPACE_SMALL)
                .role(AccessibilityRole::Group)
                .label(SharedString::from(copy::CONFIRM_ASK))
                .child(
                    body(SharedString::from(copy::CONFIRM_ASK))
                        .text_color(move || theme().foreground),
                )
                .child(
                    button()
                        .label(SharedString::from(copy::CONFIRM_NO))
                        .variant(ButtonVariant::Ghost)
                        .size(props.size)
                        .on_press(move || asking.set(false)),
                )
                .child(
                    button()
                        .label(SharedString::from(copy::CONFIRM_YES))
                        .variant(ButtonVariant::Primary)
                        .size(props.size)
                        .on_press(move || {
                            asking.set(false);
                            cx.emit(InlineConfirmEvent::Confirm)
                        }),
                )
        }))
}
