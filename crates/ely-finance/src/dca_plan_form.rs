//! 0398 DcaPlanForm: a recurring buy: amount, frequency and start date set, the contributions over the next year drawn as bars. (compose b5d59089)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, Size, bar_chart, date_picker, form, number_field, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DcaPlanForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DcaPlanFormProps {
    /// The instrument the plan buys.
    #[prop(default)]
    pub symbol: Prop<SharedString>,
    /// The amount it starts with.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<DcaPlanFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`DcaPlanForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DcaPlanFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`DcaPlanForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DcaPlanFormEvent {
    /// The plan was saved.
    #[args(amount, frequency, start)]
    Submit(f64, u32, SharedString),
}

/// a recurring buy: amount, frequency and start date set, the contributions over the next year drawn as bars.
#[component]
pub fn DcaPlanForm(props: DcaPlanFormProps, cx: Scope<DcaPlanFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let amount = signal(0.0f64);
            effect(move || amount.set(props.amount.get()));
            let frequency = signal(2u32);
            let start = signal(SharedString::default());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let per_month = move || amount.get() * [52.0 / 12.0, 26.0 / 12.0, 1.0][frequency.get() as usize % 3];
            let cumulative = move || (1..=12).map(|m| per_month() * m as f64).collect::<Vec<_>>();
            form().title(Prop::bind(move || SharedString::from(copy::DP_TITLE().replace("{symbol}", &props.symbol.get())))).submit(copy::DP_SAVE())
                .invalid(Prop::bind(move || amount.get() <= 0.0)).message(Prop::bind(move || SharedString::from(if amount.get() <= 0.0 { copy::DP_AMOUNT_NEEDED() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { DcaPlanFormVariant::Sheet => FormVariant::Sheet, DcaPlanFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(DcaPlanFormEvent::Submit(amount.get(), frequency.get(), start.get())))
                .child(
                    number_field().label(copy::DP_AMOUNT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 1e6, 10.0)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    segmented_control().label(copy::DP_FREQUENCY()).items(split(copy::DP_FREQUENCIES())).value(Prop::bind(move || frequency.get())).size(props.size)
                        .on_change(move |i: &u32| frequency.set(*i))
                )
                .child(
                    date_picker().label(copy::DP_START()).value(Prop::bind(move || start.get())).keys(split(copy::DP_KEYS())).weekdays(split(copy::DP_WEEKDAYS())).months(split(copy::DP_MONTHS())).size(props.size)
                        .on_change(move |d: &String| start.set(d.clone().into()))
                )
                .child(
                    bar_chart().label(copy::DP_PROJECTION()).series(split(copy::DP_SERIES())).categories(split(copy::DP_MONTHS())).unit(copy::DP_UNIT())
                        .values(Prop::bind(move || vec![cumulative()]))
                )
        })
    })
}
