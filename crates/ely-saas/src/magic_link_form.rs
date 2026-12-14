//! 1047 MagicLinkForm: a password-free sign-in: the email to send a one-time link to, a status line that turns to check-your-inbox once sent, and a way back to the password. (compose 3f0af7ff)

use ely_nsh_base::{FormVariant, Size, TextFieldVariant, form, link, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MagicLinkForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MagicLinkFormProps {
    /// The email to start with.
    #[prop(default)]
    pub email: Prop<SharedString>,
    /// Sending: the key spins.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<MagicLinkFormVariant>,
    /// The field's height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MagicLinkForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MagicLinkFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`MagicLinkForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MagicLinkFormEvent {
    /// The link was asked for.
    #[args(email)]
    Send(String),
    /// Signing in with a password was asked for.
    Password,
}

/// a password-free sign-in: the email to send a one-time link to, a status line that turns to check-your-inbox once sent, and a way back to the password.
#[component]
pub fn MagicLinkForm(props: MagicLinkFormProps, cx: Scope<MagicLinkFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let typed = signal(None::<String>);
            let sent = signal(false);
            let email = move || typed.get().unwrap_or_else(|| props.email.get().to_string());
            form().title(copy::ML_TITLE()).submit(copy::ML_SEND()).loading(props.loading)
                .message(Prop::bind(move || SharedString::from(if sent.get() { copy::ML_SENT() } else { copy::ML_NOTE() })))
                .variant(Prop::bind(move || match props.variant.get() { MagicLinkFormVariant::Sheet => FormVariant::Sheet, MagicLinkFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || { sent.set(true); cx.emit(MagicLinkFormEvent::Send(email())) })
                .child(
                    text_field().label(copy::ML_EMAIL()).placeholder(copy::ML_PLACEHOLDER()).value(props.email).variant(TextFieldVariant::Email).size(props.size).on_change(move |v: &String| typed.set(Some(v.clone())))
                )
                .child(
                    link().text(copy::ML_PASSWORD()).on_press(move || cx.emit(MagicLinkFormEvent::Password))
                )
        })
    })
}
