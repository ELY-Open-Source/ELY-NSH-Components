//! 1569 WaterUsage: the water used this week against last, day by day, under the week's total. (compose 7fde77d6)

use ely_nsh_base::{BarChartVariant, NumberDisplayVariant, StackVariant, bar_chart, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaterUsage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaterUsageProps {
    /// This week's total in litres.
    #[prop(default)]
    pub total: Prop<f64>,
    /// This week and last, one value per day, in litres.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<WaterUsageVariant>,
}

/// The looks of [`WaterUsage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaterUsageVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// Stacked bars.
    Stacked,
}

/// the water used this week against last, day by day, under the week's total.
#[component]
pub fn WaterUsage(props: WaterUsageProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::WU_TOTAL()).value(props.total).decimals(0).unit(copy::WU_UNIT()).variant(NumberDisplayVariant::Plain)
                )
                .child(
                    bar_chart().label(copy::WU_LABEL()).series(split(copy::WU_SERIES())).values(props.values).categories(split(copy::WU_DAYS())).unit(copy::WU_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { WaterUsageVariant::Grouped => BarChartVariant::Grouped, WaterUsageVariant::Stacked => BarChartVariant::Stacked }))
                )
        })
    })
}
