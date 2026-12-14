//! 1053 EmailVerify: confirming an email: a plate saying where the code went, the code in cells, and keys to send it again or fix the address. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, EmptyStateVariant, OtpInputVariant, Size, StackVariant, TextVariant, button, empty_state, link, otp_input, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmailVerify`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmailVerifyProps {
    /// Where the code went.
    #[prop(default)]
    pub email: Prop<SharedString>,
    /// The last code was rejected.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// A plate or an inline note.
    #[prop(default)]
    pub variant: Prop<EmailVerifyVariant>,
}

/// The looks of [`EmailVerify`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmailVerifyVariant {
    /// A plate.
    #[default]
    Plate,
    /// An inline note.
    Inline,
}

/// What a [`EmailVerify`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmailVerifyEvent {
    /// The code was typed in full.
    #[args(code)]
    Code(String),
    /// Sending the code again was asked for.
    Resend,
    /// Fixing the address was asked for.
    Edit,
}

/// confirming an email: a plate saying where the code went, the code in cells, and keys to send it again or fix the address.
#[component]
pub fn EmailVerify(props: EmailVerifyProps, cx: Scope<EmailVerifyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let sent = signal(0u32);
            stack().variant(StackVariant::Center)
                .child(
                    empty_state().title(copy::EV_TITLE()).body(Prop::bind(move || SharedString::from(copy::EV_BODY().replace("{email}", &props.email.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { EmailVerifyVariant::Plate => EmptyStateVariant::Plate, EmailVerifyVariant::Inline => EmptyStateVariant::Inline }))
                )
                .child(
                    otp_input().label(copy::EV_CODE()).length(6).invalid(props.invalid).variant(OtpInputVariant::Code).on_complete(move |v: &String| cx.emit(EmailVerifyEvent::Code(v.clone())))
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(if sent.get() > 0 { copy::EV_AGAIN() } else { copy::EV_SPAM() }))).variant(TextVariant::Muted)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::EV_RESEND()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || { sent.update(|n| *n += 1); cx.emit(EmailVerifyEvent::Resend) })
                        )
                        .child(
                            link().text(copy::EV_EDIT()).on_press(move || cx.emit(EmailVerifyEvent::Edit))
                        )
                )
        })
    })
}
