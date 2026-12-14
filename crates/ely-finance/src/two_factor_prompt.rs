//! 0467 TwoFactorPrompt: a one-time code asked for in a dialog, six cells filling as it is typed; a new code can be sent once the timer runs out. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, CountdownVariant, OtpInputVariant, Size, StackVariant, TextVariant, button, countdown, dialog, otp_input, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TwoFactorPrompt`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TwoFactorPromptProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Where the code was sent, masked.
    #[prop(default)]
    pub destination: Prop<SharedString>,
    /// When a new code may be sent, in Unix milliseconds.
    #[prop(default)]
    pub resend: Prop<f64>,
    /// The last code was wrong.
    #[prop(default)]
    pub invalid: Prop<bool>,
}

/// What a [`TwoFactorPrompt`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TwoFactorPromptEvent {
    /// A full code was entered.
    #[args(code)]
    Verify(String),
    /// A new code was asked for.
    Resend,
    /// It was dismissed.
    Close,
}

/// a one-time code asked for in a dialog, six cells filling as it is typed; a new code can be sent once the timer runs out.
#[component]
pub fn TwoFactorPrompt(props: TwoFactorPromptProps, cx: Scope<TwoFactorPromptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let units = ely_nsh_base::copy::parts(copy::TF_UNITS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            dialog().open(props.open).title(copy::TF_TITLE()).size(Size::Small).on_close(move || cx.emit(TwoFactorPromptEvent::Close))
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::TF_BODY().replace("{destination}", &props.destination.get())))).variant(TextVariant::Body)
                )
                .child(
                    otp_input().label(copy::TF_CODE()).length(6u32).invalid(props.invalid).variant(OtpInputVariant::Code)
                        .on_complete(move |c: &String| cx.emit(TwoFactorPromptEvent::Verify(c.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            countdown().label(copy::TF_WAIT()).target(props.resend).units(units).done(copy::TF_READY()).variant(CountdownVariant::Inline).size(Size::Small)
                        )
                        .child(
                            button().label(copy::TF_RESEND()).variant(ButtonVariant::Link).on_press(move || cx.emit(TwoFactorPromptEvent::Resend))
                        )
                )
        })
    })
}
