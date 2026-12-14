//! 2164 ParentalSpendLimit: a guardian's spending limit: the monthly cap, what has been spent this month against it, whether each purchase needs approval, and a PIN to save the change. (compose d6285785)

use ely_nsh_base::{ButtonVariant, NumberFieldVariant, NumberRange, OtpInputVariant, button, checkbox, form, number_field, otp_input, progress_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParentalSpendLimit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParentalSpendLimitProps {
    /// The monthly cap.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// Spent this month.
    #[prop(default)]
    pub spent: Prop<f64>,
    /// The currency.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Whether each purchase needs approval.
    #[prop(default)]
    pub required: Prop<bool>,
    /// Code or PIN boxes.
    #[prop(default)]
    pub variant: Prop<ParentalSpendLimitVariant>,
}

/// The looks of [`ParentalSpendLimit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParentalSpendLimitVariant {
    /// PIN boxes.
    #[default]
    Pin,
    /// Code boxes.
    Code,
}

/// What a [`ParentalSpendLimit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParentalSpendLimitEvent {
    /// The cap was saved with the PIN.
    #[args(limit, pin)]
    Save(f64, String),
}

/// a guardian's spending limit: the monthly cap, what has been spent this month against it, whether each purchase needs approval, and a PIN to save the change.
#[component]
pub fn ParentalSpendLimit(props: ParentalSpendLimitProps, cx: Scope<ParentalSpendLimitEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cap = signal(props.limit.get_untracked());
            effect(move || cap.set(props.limit.get()));
            let pin = signal(String::new());
            form().title(copy::PL_TITLE())
                .child(
                    number_field().label(copy::PL_CAP()).hint(copy::PL_CAP_HINT()).value(Prop::bind(move || cap.get())).range(NumberRange::new(0.0, 10_000.0, 1.0)).variant(NumberFieldVariant::Currency)
                        .on_change(move |v: &f64| { cap.set(*v) })
                )
                .child(
                    progress_bar().value(Prop::bind(move || { let c = cap.get(); if c <= 0.0 { 100.0 } else { (props.spent.get() / c * 100.0).min(100.0) } }))
                        .label(Prop::bind(move || SharedString::from(copy::PL_SPENT().replace("{n}", &format!("{:.2}", props.spent.get())).replace("{currency}", &props.currency.get()))))
                )
                .child(
                    checkbox().label(copy::PL_APPROVE()).hint(copy::PL_APPROVE_HINT()).checked(props.required)
                )
                .child(
                    otp_input().label(copy::PL_PIN()).length(4u32).on_change(move |v: &String| pin.set(v.clone()))
                        .variant(Prop::bind(move || match props.variant.get() { ParentalSpendLimitVariant::Pin => OtpInputVariant::Pin, ParentalSpendLimitVariant::Code => OtpInputVariant::Code }))
                )
                .child(
                    button().label(copy::PL_SAVE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || pin.with(|p| p.len() < 4)))
                        .on_press(move || cx.emit(ParentalSpendLimitEvent::Save(cap.get_untracked(), pin.get_untracked())))
                )
        })
    })
}
