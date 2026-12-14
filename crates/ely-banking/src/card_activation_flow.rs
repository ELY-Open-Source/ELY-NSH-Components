//! 0520 CardActivationFlow: a new card switched on in three steps: its last four digits and expiry, the code sent by text, then a PIN of its own. (compose 4b766c6f)

use ely_nsh_base::{FormWizardVariant, OtpInputVariant, Size, StackVariant, form_wizard, masked_input, otp_input, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CardActivationFlow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CardActivationFlowProps {
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<CardActivationFlowVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CardActivationFlow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardActivationFlowVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`CardActivationFlow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardActivationFlowEvent {
    /// Activation was finished.
    #[args(code, pin)]
    Activate(String, String),
}

/// a new card switched on in three steps: its last four digits and expiry, the code sent by text, then a PIN of its own.
#[component]
pub fn CardActivationFlow(props: CardActivationFlowProps, cx: Scope<CardActivationFlowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let last4 = signal(String::new());
            let expiry = signal(String::new());
            let code = signal(String::new());
            let pin = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let fields = dynamic(move || match step.get() {
                0 => stack().variant(StackVariant::Column)
                    .child(masked_input().label(copy::CA_LAST4()).mask("####").value(last4.get()).size(props.size).on_change(move |v: &String| last4.set(v.clone())))
                    .child(masked_input().label(copy::CA_EXPIRY()).mask("##/##").hint(copy::CA_EXPIRY_HINT()).value(expiry.get()).size(props.size).on_change(move |v: &String| expiry.set(v.clone())))
                    .into_element(),
                1 => otp_input().label(copy::CA_CODE()).length(6).variant(OtpInputVariant::Code).size(props.size).value(code.get()).on_change(move |v: &String| code.set(v.clone())).into_element(),
                _ => otp_input().label(copy::CA_PIN()).length(4).variant(OtpInputVariant::Pin).size(props.size).value(pin.get()).on_change(move |v: &String| pin.set(v.clone())).into_element(),
            });
            form_wizard().steps(split(copy::CA_STEPS())).value(Prop::bind(move || step.get())).next(copy::CA_NEXT()).back(copy::CA_BACK()).finish(copy::CA_FINISH()).step_label(copy::CA_STEP())
                .variant(Prop::bind(move || match props.variant.get() { CardActivationFlowVariant::Stops => FormWizardVariant::Stops, CardActivationFlowVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || cx.emit(CardActivationFlowEvent::Activate(code.get(), pin.get())))
                .child(
                    fields
                )
        })
    })
}
