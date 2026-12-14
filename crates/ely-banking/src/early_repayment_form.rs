//! 0558 EarlyRepaymentForm: paying a loan off early: an extra sum on a slider, a shorter term or a smaller payment as cards, the interest saved worked out, any penalty noted. (compose 4b766c6f)

use ely_nsh_base::{CalloutVariant, DescriptionListVariant, FormVariant, NumberRange, RadioGroupVariant, SliderVariant, callout, description_list, form, radio_group, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EarlyRepaymentForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EarlyRepaymentFormProps {
    /// The balance left.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// The yearly rate, in percent.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// The months left.
    #[prop(default)]
    pub months: Prop<u32>,
    /// The early repayment fee, in percent of the extra sum.
    #[prop(default)]
    pub penalty: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<EarlyRepaymentFormVariant>,
}

/// The looks of [`EarlyRepaymentForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EarlyRepaymentFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`EarlyRepaymentForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EarlyRepaymentFormEvent {
    /// The early repayment was made.
    #[args(extra, choice)]
    Submit(f64, u32),
}

/// paying a loan off early: an extra sum on a slider, a shorter term or a smaller payment as cards, the interest saved worked out, any penalty noted.
#[component]
pub fn EarlyRepaymentForm(props: EarlyRepaymentFormProps, cx: Scope<EarlyRepaymentFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let extra = signal(0.0f64);
            let choice = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cost = move |p: f64, n: f64| { let r = props.rate.get() / 1200.0; let pay = if r > 0.0 { p * r / (1.0 - (1.0 + r).powf(-n)) } else { p / n.max(1.0) }; pay * n - p };
            let saved = move || (cost(props.balance.get(), props.months.get() as f64) - cost((props.balance.get() - extra.get()).max(0.0), props.months.get() as f64)).max(0.0);
            form().title(copy::EP_TITLE()).submit(copy::EP_PAY())
                .variant(Prop::bind(move || match props.variant.get() { EarlyRepaymentFormVariant::Sheet => FormVariant::Sheet, EarlyRepaymentFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(EarlyRepaymentFormEvent::Submit(extra.get(), choice.get())))
                .child(
                    slider().label(copy::EP_EXTRA()).format(copy::EP_EXTRA_VALUE()).value(Prop::bind(move || vec![extra.get()])).variant(SliderVariant::Bar)
                        .range(Prop::bind(move || NumberRange::new(0.0, props.balance.get().max(1.0), 100.0)))
                        .on_change(move |v: &Vec<f64>| if let Some(x) = v.first() { extra.set(*x) })
                )
                .child(
                    radio_group().label(copy::EP_CHOICE()).items(split(copy::EP_CHOICES())).hints(split(copy::EP_CHOICE_HINTS())).value(Prop::bind(move || choice.get())).variant(RadioGroupVariant::Card)
                        .on_change(move |i: &u32| choice.set(*i))
                )
                .child(
                    description_list().title(copy::EP_EFFECT()).terms(split(copy::EP_EFFECT_NAMES())).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || vec![format!("{:.2}", saved()).into(), format!("{:.2}", extra.get() * props.penalty.get() / 100.0).into(), format!("{:.2}", (props.balance.get() - extra.get()).max(0.0)).into()]))
                )
                .child(
                    callout().title(copy::EP_NOTE()).body(copy::EP_NOTE_BODY()).variant(CalloutVariant::Note)
                )
        })
    })
}
