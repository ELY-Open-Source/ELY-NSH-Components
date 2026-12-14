//! 2616 WebhookTrigger: starting a workflow from a webhook: the address to call with a key to copy it, the signing secret, the recent calls with status and time, and a key to send a test call. (compose 56501100)

use ely_nsh_base::{ButtonVariant, CopyButtonVariant, DataTableVariant, PasswordFieldVariant, Size, StackVariant, button, copy_button, data_table, input_affix, password_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WebhookTrigger`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WebhookTriggerProps {
    /// The webhook address.
    #[prop(default)]
    pub url: Prop<SharedString>,
    /// The signing secret.
    #[prop(default)]
    pub secret: Prop<SharedString>,
    /// Each recent call: time, status, milliseconds.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Outline or striped.
    #[prop(default)]
    pub variant: Prop<WebhookTriggerVariant>,
}

/// The looks of [`WebhookTrigger`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WebhookTriggerVariant {
    /// Outline.
    #[default]
    Outline,
    /// Striped.
    Striped,
}

/// What a [`WebhookTrigger`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WebhookTriggerEvent {
    /// Send test was pressed.
    Test,
}

/// starting a workflow from a webhook: the address to call with a key to copy it, the signing secret, the recent calls with status and time, and a key to send a test call.
#[component]
pub fn WebhookTrigger(props: WebhookTriggerProps, cx: Scope<WebhookTriggerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            input_affix().label(copy::WH_URL()).value(props.url).prefix(copy::WH_METHOD()).disabled(true).size(Size::Small)
                        )
                        .child(
                            copy_button().value(props.url).label(copy::WH_COPY()).variant(CopyButtonVariant::Outline).size(Size::Small)
                        )
                )
                .child(
                    password_field().label(copy::WH_SECRET()).value(props.secret).hint(copy::WH_SECRET_HINT()).reveal(copy::WH_REVEAL()).variant(PasswordFieldVariant::Current).size(Size::Small).disabled(true)
                )
                .child(
                    data_table().label(copy::WH_CALLS()).columns(split(copy::WH_COLUMNS())).rows(props.rows).empty(copy::WH_EMPTY()).sort(copy::WH_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { WebhookTriggerVariant::Outline => DataTableVariant::Outline, WebhookTriggerVariant::Striped => DataTableVariant::Striped }))
                )
                .child(
                    button().label(copy::WH_TEST()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(WebhookTriggerEvent::Test))
                )
        })
    })
}
