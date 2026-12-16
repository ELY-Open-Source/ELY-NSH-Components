//! 1063 SessionExpired: a session that timed out: a dialog over the work saying so, the password to carry on as the same person, and a key to sign out instead. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, DialogVariant, LoadingButtonVariant, PasswordFieldVariant, StackVariant, button, dialog, loading_button, password_field, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SessionExpired`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SessionExpiredProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Who was signed in.
    #[prop(default)]
    pub email: Prop<SharedString>,
    /// Why the last password failed; empty shows none.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Signing in: the key spins.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// An outlined or alarm panel.
    #[prop(default)]
    pub variant: Prop<SessionExpiredVariant>,
}

/// The looks of [`SessionExpired`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SessionExpiredVariant {
    /// An outlined panel.
    #[default]
    Outline,
    /// An alarm panel.
    Destructive,
}

/// What a [`SessionExpired`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SessionExpiredEvent {
    /// Signing in again was asked for.
    #[args(password)]
    Resume(String),
    /// Signing out was asked for.
    SignOut,
}

/// a session that timed out: a dialog over the work saying so, the password to carry on as the same person, and a key to sign out instead.
#[component]
pub fn SessionExpired(props: SessionExpiredProps, cx: Scope<SessionExpiredEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pass = signal(String::new());
            dialog().open(props.open).title(copy::SE_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { SessionExpiredVariant::Outline => DialogVariant::Outline, SessionExpiredVariant::Destructive => DialogVariant::Destructive }))
                .on_close(move || cx.emit(SessionExpiredEvent::SignOut))
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::SE_BODY().replace("{email}", &props.email.get()))))
                )
                .child(
                    password_field().label(copy::SE_PASSWORD()).reveal(copy::SE_REVEAL()).variant(PasswordFieldVariant::Current).hint(props.error).invalid(Prop::bind(move || !props.error.get().is_empty()))
                        .on_change(move |v: &String| pass.set(v.clone())).on_submit(move |v: &String| cx.emit(SessionExpiredEvent::Resume(v.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            loading_button().label(copy::SE_RESUME()).loading(props.loading).variant(LoadingButtonVariant::Primary).on_press(move || cx.emit(SessionExpiredEvent::Resume(pass.get())))
                        )
                        .child(
                            button().label(copy::SE_SIGN_OUT()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(SessionExpiredEvent::SignOut))
                        )
                )
        })
    })
}
