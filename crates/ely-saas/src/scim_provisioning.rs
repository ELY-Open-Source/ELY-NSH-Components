//! 1092 ScimProvisioning: automatic user sync from an identity provider: a switch to turn it on, the endpoint and token to paste into the provider, and the latest sync lines. (compose ffc44666)

use ely_nsh_base::{LogViewerVariant, Size, StackVariant, code_block, copy_button, inline_confirm, log_viewer, password_field, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScimProvisioning`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScimProvisioningProps {
    /// The SCIM base URL.
    #[prop(default)]
    pub endpoint: Prop<SharedString>,
    /// The bearer token.
    #[prop(default)]
    pub token: Prop<SharedString>,
    /// The latest sync lines, oldest first, each LEVEL: message.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// A console or bare log.
    #[prop(default)]
    pub variant: Prop<ScimProvisioningVariant>,
}

/// The looks of [`ScimProvisioning`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScimProvisioningVariant {
    /// A console.
    #[default]
    Console,
    /// A bare log.
    Bare,
}

/// What a [`ScimProvisioning`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScimProvisioningEvent {
    /// Syncing was turned on or off.
    #[args(on)]
    Enable(bool),
    /// A new token was asked for.
    Rotate,
}

/// automatic user sync from an identity provider: a switch to turn it on, the endpoint and token to paste into the provider, and the latest sync lines.
#[component]
pub fn ScimProvisioning(props: ScimProvisioningProps, cx: Scope<ScimProvisioningEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::SC_ENABLE()).hint(copy::SC_HINT()).on(copy::SC_ON()).off(copy::SC_OFF()).on_change(move |v: &bool| cx.emit(ScimProvisioningEvent::Enable(*v)))
                )
                .child(
                    code_block().code(props.endpoint).title(copy::SC_ENDPOINT()).copy(copy::SC_COPY())
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            password_field().label(copy::SC_TOKEN()).value(props.token).reveal(copy::SC_REVEAL()).size(Size::Small)
                        )
                        .child(
                            copy_button().value(props.token).label(copy::SC_COPY_TOKEN()).size(Size::Small)
                        )
                        .child(
                            inline_confirm().action(copy::SC_ROTATE()).prompt(copy::SC_ROTATE_SURE()).confirm(copy::SC_YES()).cancel(copy::SC_NO()).done(copy::SC_ROTATED()).size(Size::Small).on_confirm(move || cx.emit(ScimProvisioningEvent::Rotate))
                        )
                )
                .child(
                    log_viewer().label(copy::SC_LOG()).lines(props.lines).placeholder(copy::SC_FILTER()).levels(split(copy::SC_LEVELS())).follow(copy::SC_FOLLOW()).paused(copy::SC_PAUSED())
                        .variant(Prop::bind(move || match props.variant.get() { ScimProvisioningVariant::Console => LogViewerVariant::Console, ScimProvisioningVariant::Bare => LogViewerVariant::Bare }))
                )
        })
    })
}
