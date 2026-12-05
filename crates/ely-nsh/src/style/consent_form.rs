//! ConsentForm: the terms, a checkbox that accepts them, then Decline and Accept; Accept waits for the checkbox.

use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    checkbox::checkbox,
    stack::space,
    tokens::{SPACE_SMALL, Size},
    typography::body,
};
use crate::copy;

/// The props of [`ConsentForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConsentFormProps {
    /// The terms.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The checkbox's label.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The controls' size, and the gap between the parts.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Nothing takes input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The answer is in flight: Accept shows it is working.
    #[prop(default)]
    pub busy: Prop<bool>,
}

/// The events of a [`ConsentForm`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConsentFormEvent {
    /// Accept was pressed with the checkbox on.
    Accept,
    /// Decline was pressed.
    Decline,
}

/// The terms in body text, so the checkbox and buttons stand out by weight.
#[component]
pub fn ConsentForm(props: ConsentFormProps, cx: Scope<ConsentFormEvent>) -> impl IntoElement {
    let agreed = signal(false);
    view()
        .flex_col()
        .gap(move || space(props.size.get()))
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(body(props.text))
        .child(
            checkbox()
                .label(props.label)
                .checked(move || agreed.get())
                .size(props.size)
                .disabled(props.disabled)
                .on_change(move |on: &bool| agreed.set(*on)),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(SPACE_SMALL)
                .child(
                    button()
                        .label(SharedString::from(copy::CONSENT_DECLINE))
                        .variant(ButtonVariant::Ghost)
                        .size(props.size)
                        .disabled(props.disabled)
                        .on_press(move || cx.emit(ConsentFormEvent::Decline)),
                )
                .child(
                    button()
                        .label(SharedString::from(copy::CONSENT_ACCEPT))
                        .variant(ButtonVariant::Primary)
                        .size(props.size)
                        .disabled(move || props.disabled.get() || !agreed.get())
                        .busy(props.busy)
                        .on_press(move || {
                            if agreed.get_untracked() && !props.busy.get_untracked() {
                                cx.emit(ConsentFormEvent::Accept);
                            }
                        }),
                ),
        )
}
