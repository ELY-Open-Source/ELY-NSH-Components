//! 0551 LoanCalculator: a loan worked out as it is set: amount and term on sliders, the rate typed, the monthly payment large and the split of principal and interest as a donut. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, NumberFieldVariant, NumberRange, PanelVariant, PieChartVariant, Size, SliderVariant, button, number_display, number_field, panel, pie_chart, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoanCalculator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoanCalculatorProps {
    /// The amount to start with.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// The term to start with, in months.
    #[prop(default)]
    pub term: Prop<f64>,
    /// The yearly rate to start with, in percent.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Donut or pie split.
    #[prop(default)]
    pub variant: Prop<LoanCalculatorVariant>,
}

/// The looks of [`LoanCalculator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoanCalculatorVariant {
    /// A ring with the total inside.
    #[default]
    Donut,
    /// A full pie.
    Pie,
}

/// What a [`LoanCalculator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoanCalculatorEvent {
    /// Applying with these terms was asked for.
    #[args(amount, term, rate)]
    Apply(f64, u32, f64),
}

/// a loan worked out as it is set: amount and term on sliders, the rate typed, the monthly payment large and the split of principal and interest as a donut.
#[component]
pub fn LoanCalculator(props: LoanCalculatorProps, cx: Scope<LoanCalculatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let amount = signal(0.0f64);
            let term = signal(0.0f64);
            let rate = signal(0.0f64);
            effect(move || { amount.set(props.amount.get()); term.set(props.term.get()); rate.set(props.rate.get()); });
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let monthly = move || { let (p, n, r) = (amount.get(), term.get().max(1.0), rate.get() / 1200.0); if r > 0.0 { p * r / (1.0 - (1.0 + r).powf(-n)) } else { p / n } };
            panel().title(copy::LC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    slider().label(copy::LC_AMOUNT()).format(copy::LC_AMOUNT_VALUE()).value(Prop::bind(move || vec![amount.get()])).range(NumberRange::new(1000.0, 500000.0, 1000.0)).variant(SliderVariant::Bar)
                        .on_change(move |v: &Vec<f64>| if let Some(x) = v.first() { amount.set(*x) })
                )
                .child(
                    slider().label(copy::LC_TERM()).format(copy::LC_TERM_VALUE()).value(Prop::bind(move || vec![term.get()])).range(NumberRange::new(6.0, 360.0, 6.0)).variant(SliderVariant::Steps)
                        .on_change(move |v: &Vec<f64>| if let Some(x) = v.first() { term.set(*x) })
                )
                .child(
                    number_field().label(copy::LC_RATE()).value(Prop::bind(move || rate.get())).range(NumberRange::new(0.0, 40.0, 0.01)).variant(NumberFieldVariant::Percent)
                        .on_change(move |v: &f64| rate.set(*v))
                )
                .child(
                    number_display().label(copy::LC_MONTHLY()).value(Prop::bind(monthly)).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    pie_chart().label(copy::LC_SPLIT()).slices(split(copy::LC_PARTS())).unit(props.currency).total(copy::LC_TOTAL())
                        .values(Prop::bind(move || vec![amount.get(), (monthly() * term.get() - amount.get()).max(0.0)]))
                        .variant(Prop::bind(move || match props.variant.get() { LoanCalculatorVariant::Donut => PieChartVariant::Donut, LoanCalculatorVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    button().label(copy::LC_APPLY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(LoanCalculatorEvent::Apply(amount.get(), term.get() as u32, rate.get())))
                )
        })
    })
}
