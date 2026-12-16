//! 1049 ForgotPassword: asking for a reset link: the email it goes to, a send key that turns to send-again once used, and a link back to sign in. (compose ffc44666)

use ely_nsh_base::{HeadingVariant, LoadingButtonVariant, Size, StackVariant, TextFieldVariant, TextVariant, heading, link, loading_button, stack, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ForgotPassword`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ForgotPasswordProps {
    /// Sending: the key spins.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A solid or outlined key.
    #[prop(default)]
    pub variant: Prop<ForgotPasswordVariant>,
    /// The field and key height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ForgotPassword`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ForgotPasswordVariant {
    /// A solid key.
    #[default]
    Primary,
    /// An outlined key.
    Outline,
}

/// What a [`ForgotPassword`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ForgotPasswordEvent {
    /// The reset link was asked for.
    #[args(email)]
    Send(String),
    /// Going back to sign in was asked for.
    Back,
}

/// asking for a reset link: the email it goes to, a send key that turns to send-again once used, and a link back to sign in.
#[component]
pub fn ForgotPassword(props: ForgotPasswordProps, cx: Scope<ForgotPasswordEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let email = signal(String::new());
            let sent = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::FP_TITLE()).variant(HeadingVariant::Title)
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(if sent.get() { copy::FP_SENT() } else { copy::FP_BODY() }))).variant(TextVariant::Muted)
                )
                .child(
                    text_field().label(copy::FP_EMAIL()).placeholder(copy::FP_PLACEHOLDER()).variant(TextFieldVariant::Email).size(props.size).on_change(move |v: &String| email.set(v.clone()))
                )
                .child(
                    loading_button().label(Prop::bind(move || SharedString::from(if sent.get() { copy::FP_AGAIN() } else { copy::FP_SEND() }))).loading(props.loading).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { ForgotPasswordVariant::Primary => LoadingButtonVariant::Primary, ForgotPasswordVariant::Outline => LoadingButtonVariant::Outline }))
                        .on_press(move || { sent.set(true); cx.emit(ForgotPasswordEvent::Send(email.get())) })
                )
                .child(
                    link().text(copy::FP_BACK()).on_press(move || cx.emit(ForgotPasswordEvent::Back))
                )
        })
    })
}
