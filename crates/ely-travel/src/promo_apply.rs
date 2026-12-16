//! 1746 PromoApply: a promo code: a field to type it, a key to apply it, and the saving or the reason it failed. (compose cd2e5442)

use ely_nsh_base::{AlertVariant, ButtonVariant, OtpInputVariant, StackVariant, TagVariant, alert, button, otp_input, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PromoApply`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PromoApplyProps {
    /// The code typed.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The saving, as shown; empty while none is applied.
    #[prop(default)]
    pub saving: Prop<SharedString>,
    /// The code was refused.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Letters or a code box.
    #[prop(default)]
    pub variant: Prop<PromoApplyVariant>,
}

/// The looks of [`PromoApply`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PromoApplyVariant {
    /// Letter cells.
    #[default]
    Letters,
    /// A code box.
    Code,
}

/// What a [`PromoApply`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PromoApplyEvent {
    /// Apply was pressed with the code.
    #[args(code)]
    Apply(String),
}

/// a promo code: a field to type it, a key to apply it, and the saving or the reason it failed.
#[component]
pub fn PromoApply(props: PromoApplyProps, cx: Scope<PromoApplyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let typed = signal(props.code.get_untracked().to_string());
            effect(move || typed.set(props.code.get().to_string()));
            let result = dynamic(move || if props.invalid.get() { alert().title(copy::PA_FAILED()).body(copy::PA_FAILED_BODY()).variant(AlertVariant::Danger).into_element() } else { tag().label(Prop::bind(move || SharedString::from(copy::PA_SAVED().replace("{saving}", &props.saving.get())))).variant(TagVariant::Rail).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            otp_input().label(copy::PA_LABEL()).value(props.code).length(6u32).invalid(props.invalid)
                                .variant(Prop::bind(move || match props.variant.get() { PromoApplyVariant::Letters => OtpInputVariant::Letters, PromoApplyVariant::Code => OtpInputVariant::Code }))
                                .on_change(move |v: &String| typed.set(v.clone()))
                        )
                        .child(
                            button().label(copy::PA_APPLY()).variant(ButtonVariant::Outline).on_press(move || cx.emit(PromoApplyEvent::Apply(typed.get_untracked())))
                        )
                )
                .child(
                    result
                )
        })
    })
}
