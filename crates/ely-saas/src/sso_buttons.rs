//! 1046 SsoButtons: single sign-on: a key per identity provider, then a work email that finds the company's own SAML connection. (compose ffc44666)

use ely_nsh_base::{ButtonGroupVariant, ButtonVariant, DividerVariant, Size, StackVariant, TextFieldVariant, button, button_group, divider, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SsoButtons`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SsoButtonsProps {
    /// The identity providers offered.
    #[prop(default)]
    pub providers: Prop<Vec<SharedString>>,
    /// Outlined or solid keys.
    #[prop(default)]
    pub variant: Prop<SsoButtonsVariant>,
    /// The keys' height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SsoButtons`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SsoButtonsVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Solid keys.
    Primary,
}

/// What a [`SsoButtons`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SsoButtonsEvent {
    /// A provider's key was pressed.
    #[args(provider)]
    Provider(u32),
    /// The work email was sent to find its connection.
    #[args(email)]
    Domain(String),
}

/// single sign-on: a key per identity provider, then a work email that finds the company's own SAML connection.
#[component]
pub fn SsoButtons(props: SsoButtonsProps, cx: Scope<SsoButtonsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let email = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    button_group().label(copy::SB_LABEL()).items(props.providers).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { SsoButtonsVariant::Outline => ButtonGroupVariant::Outline, SsoButtonsVariant::Primary => ButtonGroupVariant::Primary }))
                        .on_press(move |i: &u32| cx.emit(SsoButtonsEvent::Provider(*i)))
                )
                .child(
                    divider().label(copy::SB_OR()).variant(DividerVariant::Rule)
                )
                .child(
                    text_field().label(copy::SB_WORK()).placeholder(copy::SB_WORK_HINT()).variant(TextFieldVariant::Email).size(props.size)
                        .on_change(move |v: &String| email.set(v.clone()))
                        .on_submit(move |v: &String| cx.emit(SsoButtonsEvent::Domain(v.clone())))
                )
                .child(
                    button().label(copy::SB_CONTINUE()).variant(ButtonVariant::Quiet).size(props.size).on_press(move || cx.emit(SsoButtonsEvent::Domain(email.get())))
                )
        })
    })
}
