//! 2379 SolarSavings: what the panels save: savings this month, over their life and in carbon, the solar used at home against exported, and savings month by month. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, KpiStripVariant, PieChartVariant, StackVariant, bar_chart, kpi_strip, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SolarSavings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SolarSavingsProps {
    /// This month, lifetime and carbon avoided.
    #[prop(default)]
    pub savings: Prop<Vec<SharedString>>,
    /// Solar used at home and exported, in kWh.
    #[prop(default)]
    pub uses: Prop<Vec<f64>>,
    /// The months.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Savings each month.
    #[prop(default)]
    pub monthly: Prop<Vec<f64>>,
    /// A donut or a pie.
    #[prop(default)]
    pub variant: Prop<SolarSavingsVariant>,
}

/// The looks of [`SolarSavings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SolarSavingsVariant {
    /// A donut.
    #[default]
    Donut,
    /// A pie.
    Pie,
}

/// what the panels save: savings this month, over their life and in carbon, the solar used at home against exported, and savings month by month.
#[component]
pub fn SolarSavings(props: SolarSavingsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::SA_SAVINGS()).items(split(copy::SA_ITEMS())).values(props.savings).variant(KpiStripVariant::Ink)
                )
                .child(
                    pie_chart().label(copy::SA_USE()).slices(split(copy::SA_SLICES())).values(props.uses).unit(copy::SA_KWH()).total(copy::SA_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { SolarSavingsVariant::Donut => PieChartVariant::Donut, SolarSavingsVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    bar_chart().label(copy::SA_MONTHLY()).series(split(copy::SA_SERIES())).values(Prop::bind(move || vec![props.monthly.get()])).categories(props.months).unit(copy::SA_CURRENCY()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
