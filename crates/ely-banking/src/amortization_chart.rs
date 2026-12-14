//! 0559 AmortizationChart: how a loan pays down: the balance falling year by year as a line, each year's principal stacked on its interest as bars. (compose 4b766c6f)

use ely_nsh_base::{BarChartVariant, LineChartVariant, StackVariant, bar_chart, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AmortizationChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AmortizationChartProps {
    /// The amount borrowed.
    #[prop(default)]
    pub principal: Prop<f64>,
    /// The yearly rate, in percent.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// The term, in years.
    #[prop(default)]
    pub years: Prop<u32>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Line or area balance.
    #[prop(default)]
    pub variant: Prop<AmortizationChartVariant>,
}

/// The looks of [`AmortizationChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AmortizationChartVariant {
    /// A line.
    #[default]
    Line,
    /// A filled area.
    Area,
}

/// how a loan pays down: the balance falling year by year as a line, each year's principal stacked on its interest as bars.
#[component]
pub fn AmortizationChart(props: AmortizationChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let yearly = move || {
                let (p, n, r) = (props.principal.get(), props.years.get().max(1) * 12, props.rate.get() / 1200.0);
                let pay = if r > 0.0 { p * r / (1.0 - (1.0 + r).powf(-(n as f64))) } else { p / n as f64 };
                let (mut balance, mut out) = (p, Vec::new());
                for _ in 0..props.years.get().max(1) {
                    let (mut principal, mut interest) = (0.0, 0.0);
                    for _ in 0..12 { let i = balance * r; principal += pay - i; interest += i; balance = (balance - (pay - i)).max(0.0); }
                    out.push((balance, principal, interest));
                }
                out
            };
            let ticks = move || (1..=props.years.get().max(1)).map(|y| SharedString::from(y.to_string())).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    line_chart().label(copy::AM_BALANCE()).series(split(copy::AM_BALANCE_SERIES())).ticks(Prop::bind(ticks)).unit(props.currency)
                        .values(Prop::bind(move || vec![yearly().iter().map(|y| y.0).collect::<Vec<_>>()]))
                        .variant(Prop::bind(move || match props.variant.get() { AmortizationChartVariant::Line => LineChartVariant::Line, AmortizationChartVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    bar_chart().label(copy::AM_SPLIT()).series(split(copy::AM_SPLIT_SERIES())).categories(Prop::bind(ticks)).unit(props.currency).variant(BarChartVariant::Stacked)
                        .values(Prop::bind(move || { let y = yearly(); vec![y.iter().map(|v| v.1).collect::<Vec<_>>(), y.iter().map(|v| v.2).collect::<Vec<_>>()] }))
                )
        })
    })
}
