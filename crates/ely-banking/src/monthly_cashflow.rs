//! 0481 MonthlyCashflow: money in against money out by month as bars, the period's totals and net in a strip above. (compose e926d1c2)

use ely_nsh_base::{BarChartVariant, KpiStripVariant, StackVariant, bar_chart, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MonthlyCashflow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MonthlyCashflowProps {
    /// The month names.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Money in per month.
    #[prop(default)]
    pub inflow: Prop<Vec<f64>>,
    /// Money out per month.
    #[prop(default)]
    pub outflow: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<MonthlyCashflowVariant>,
}

/// The looks of [`MonthlyCashflow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MonthlyCashflowVariant {
    /// Bars side by side.
    #[default]
    Grouped,
    /// Bars on one another.
    Stacked,
}

/// money in against money out by month as bars, the period's totals and net in a strip above.
#[component]
pub fn MonthlyCashflow(props: MonthlyCashflowProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let totals = move || {
                let (i, o) = (props.inflow.with(|v| v.iter().sum::<f64>()), props.outflow.with(|v| v.iter().sum::<f64>()));
                [i, o, i - o].iter().map(|v| SharedString::from(format!("{v:.2} {}", props.currency.get()))).collect::<Vec<_>>()
            };
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::MC_TOTALS()).items(split(copy::MC_FIGURES())).values(Prop::bind(totals)).variant(KpiStripVariant::Strip)
                )
                .child(
                    bar_chart().label(copy::MC_TITLE()).series(split(copy::MC_SERIES())).categories(props.months).unit(props.currency)
                        .values(Prop::bind(move || vec![props.inflow.get(), props.outflow.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { MonthlyCashflowVariant::Grouped => BarChartVariant::Grouped, MonthlyCashflowVariant::Stacked => BarChartVariant::Stacked }))
                )
        })
    })
}
