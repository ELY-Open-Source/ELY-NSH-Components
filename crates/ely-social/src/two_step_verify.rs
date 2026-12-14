//! 1955 TwoStepVerify: turning on two-step sign-in: the method, the code to scan with its key written out, the six digits to confirm, then the backup codes. (compose 514165b9)

use ely_nsh_base::{CodeBlockVariant, CodeVariant, FormWizardVariant, OtpInputVariant, QrCodeVariant, RadioGroupVariant, StackVariant, code, code_block, form_wizard, otp_input, qr_code, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TwoStepVerify`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TwoStepVerifyProps {
    /// The key the authenticator app is set up with.
    #[prop(default)]
    pub secret: Prop<SharedString>,
    /// The backup codes.
    #[prop(default)]
    pub codes: Prop<Vec<SharedString>>,
    /// The digits entered were wrong.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Code or pin digits.
    #[prop(default)]
    pub variant: Prop<TwoStepVerifyVariant>,
}

/// The looks of [`TwoStepVerify`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TwoStepVerifyVariant {
    /// Code digits.
    #[default]
    Code,
    /// Pin digits.
    Pin,
}

/// What a [`TwoStepVerify`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TwoStepVerifyEvent {
    /// The method changed: 0 authenticator app, 1 text message, 2 security key.
    #[args(method)]
    Method(u32),
    /// Digits were entered to confirm.
    #[args(code)]
    Verify(String),
}

/// turning on two-step sign-in: the method, the code to scan with its key written out, the six digits to confirm, then the backup codes.
#[component]
pub fn TwoStepVerify(props: TwoStepVerifyProps, cx: Scope<TwoStepVerifyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let step = signal(0u32);
            let fields = dynamic(move || match step.get() {
              0 => radio_group().label(copy::TS_METHOD()).items(split(copy::TS_METHODS())).hints(split(copy::TS_METHOD_HINTS())).value(0u32).variant(RadioGroupVariant::Card).on_change(move |i: &u32| cx.emit(TwoStepVerifyEvent::Method(*i))).into_element(),
              1 => stack().variant(StackVariant::Column)
                .child(qr_code().value(props.secret.get()).label(copy::TS_QR()).caption(copy::TS_QR_HINT()).variant(QrCodeVariant::Ink))
                .child(code().text(props.secret.get()).variant(CodeVariant::Ink))
                .child(otp_input().label(copy::TS_ENTER()).length(6u32).invalid(props.invalid.get())
                  .variant(match props.variant.get() { TwoStepVerifyVariant::Code => OtpInputVariant::Code, TwoStepVerifyVariant::Pin => OtpInputVariant::Pin })
                  .on_complete(move |v: &String| cx.emit(TwoStepVerifyEvent::Verify(v.clone())))).into_element(),
              _ => code_block().title(copy::TS_BACKUP()).copy(copy::TS_COPY()).code(props.codes.with(|c| SharedString::from(c.join("\n")))).variant(CodeBlockVariant::Panel).into_element() });
            form_wizard().steps(split(copy::TS_STEPS())).value(step).next(copy::TS_NEXT()).back(copy::TS_BACK()).finish(copy::TS_DONE()).step_label(copy::TS_STEP()).variant(FormWizardVariant::Numbered)
                .on_change(move |i: &u32| step.set(*i))
                .child(
                    fields
                )
        })
    })
}
