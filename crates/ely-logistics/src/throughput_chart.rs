//! 0807 ThroughputChart: units moved per hour across the day by shift as bars, with the peak hour and its rate as a figure. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, StackVariant, StatCardVariant, bar_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ThroughputChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ThroughputChartProps {
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// The shifts.
    #[prop(default)]
    pub shifts: Prop<Vec<SharedString>>,
    /// Each shift's units per hour.
    #[prop(default)]
    pub units: Prop<Vec<Vec<f64>>>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<ThroughputChartVariant>,
}

/// The looks of [`ThroughputChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ThroughputChartVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// Stacked bars.
    Stacked,
}

/// units moved per hour across the day by shift as bars, with the peak hour and its rate as a figure.
#[component]
pub fn ThroughputChart(props: ThroughputChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let peak = move || props.units.with(|u| { let n = u.iter().map(|r| r.len()).max().unwrap_or(0);
                (0..n).map(|i| (i, u.iter().map(|r| r.get(i).copied().unwrap_or_default()).sum::<f64>())).fold((0usize, 0.0f64), |a, b| if b.1 > a.1 { b } else { a }) });
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::TH_PEAK()).value(Prop::bind(move || SharedString::from(format!("{:.0}", peak().1))))
                        .period(Prop::bind(move || SharedString::from(copy::TH_AT().replace("{hour}", &props.hours.with(|h| h.get(peak().0).cloned().unwrap_or_default()))))).up(copy::TH_UP()).down(copy::TH_DOWN()).variant(StatCardVariant::Ink)
                )
                .child(
                    bar_chart().label(copy::TH_CHART()).series(props.shifts).values(props.units).categories(props.hours).unit(copy::TH_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { ThroughputChartVariant::Grouped => BarChartVariant::Grouped, ThroughputChartVariant::Stacked => BarChartVariant::Stacked }))
                )
        })
    })
}
