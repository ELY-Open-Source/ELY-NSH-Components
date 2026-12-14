//! 1051 MfaSetup: turning on two-step sign-in: a QR code and the secret to type by hand, the first six-digit code to prove the app works, then recovery codes to keep. (compose 3f0af7ff)

use ely_nsh_base::{CalloutVariant, CodeVariant, FormWizardVariant, OtpInputVariant, QrCodeVariant, Size, StackVariant, TextVariant, callout, code, code_block, copy_button, form_wizard, otp_input, qr_code, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MfaSetup`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MfaSetupProps {
    /// The account the authenticator names.
    #[prop(default)]
    pub account: Prop<SharedString>,
    /// The shared secret, in base32.
    #[prop(default)]
    pub secret: Prop<SharedString>,
    /// The recovery codes.
    #[prop(default)]
    pub codes: Prop<Vec<SharedString>>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<MfaSetupVariant>,
    /// The code cells' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MfaSetup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MfaSetupVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`MfaSetup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MfaSetupEvent {
    /// The first code was typed in full.
    #[args(code)]
    Verify(String),
    /// Setup was finished.
    Done,
}

/// turning on two-step sign-in: a QR code and the secret to type by hand, the first six-digit code to prove the app works, then recovery codes to keep.
#[component]
pub fn MfaSetup(props: MfaSetupProps, cx: Scope<MfaSetupEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let typed = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let fields = dynamic(move || match step.get() {
                0 => stack().variant(StackVariant::Column)
                    .child(qr_code().value(SharedString::from(format!("otpauth://totp/{}?secret={}", props.account.get(), props.secret.get()))).label(copy::MF_QR()).caption(copy::MF_SCAN()).variant(QrCodeVariant::Ink))
                    .child(text().text(copy::MF_MANUAL()).variant(TextVariant::Muted))
                    .child(stack().variant(StackVariant::Row).child(code().text(props.secret.get()).variant(CodeVariant::Ink)).child(copy_button().value(props.secret.get()).label(copy::MF_COPY()).size(Size::Small)))
                    .into_element(),
                1 => otp_input().label(copy::MF_CODE()).length(6).variant(OtpInputVariant::Code).size(props.size).value(typed.get())
                    .on_change(move |v: &String| typed.set(v.clone())).on_complete(move |v: &String| cx.emit(MfaSetupEvent::Verify(v.clone()))).into_element(),
                _ => stack().variant(StackVariant::Column)
                    .child(callout().title(copy::MF_SAVE()).body(copy::MF_SAVE_BODY()).variant(CalloutVariant::Warning))
                    .child(code_block().code(SharedString::from(props.codes.get().join("\n"))).title(copy::MF_CODES()).copy(copy::MF_COPY_ALL()))
                    .into_element(),
            });
            form_wizard().steps(split(copy::MF_STEPS())).value(Prop::bind(move || step.get())).next(copy::MF_NEXT()).back(copy::MF_BACK()).finish(copy::MF_FINISH()).step_label(copy::MF_STEP())
                .variant(Prop::bind(move || match props.variant.get() { MfaSetupVariant::Stops => FormWizardVariant::Stops, MfaSetupVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || cx.emit(MfaSetupEvent::Done))
                .child(
                    fields
                )
        })
    })
}
