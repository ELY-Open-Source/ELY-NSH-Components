//! 1196 DeployFrequencyChart: how often each environment ships: the deploys per day on average with the change from the previous period, and the weekly deploys per environment as bars. (compose 82517136)

use ely_nsh_base::{BarChartVariant, StackVariant, bar_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeployFrequencyChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeployFrequencyChartProps {
    /// The week names.
    #[prop(default)]
    pub weeks: Prop<Vec<SharedString>>,
    /// The environments.
    #[prop(default)]
    pub environments: Prop<Vec<SharedString>>,
    /// Each environment's deploys per week.
    #[prop(default)]
    pub counts: Prop<Vec<Vec<f64>>>,
    /// Deploys per day in the previous period.
    #[prop(default)]
    pub previous: Prop<f64>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<DeployFrequencyChartVariant>,
}

/// The looks of [`DeployFrequencyChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeployFrequencyChartVariant {
    /// Grouped.
    #[default]
    Grouped,
    /// Stacked.
    Stacked,
}

/// how often each environment ships: the deploys per day on average with the change from the previous period, and the weekly deploys per environment as bars.
#[component]
pub fn DeployFrequencyChart(props: DeployFrequencyChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let daily = move || props.counts.with(|c| props.weeks.with(|w| if w.is_empty() { 0.0 } else { c.iter().flatten().sum::<f64>() / (w.len() as f64 * 7.0) }));
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::DF_DAILY()).up(copy::DF_UP()).down(copy::DF_DOWN()).period(copy::DF_PERIOD())
                        .value(Prop::bind(move || SharedString::from(copy::DF_PER_DAY().replace("{n}", &format!("{:.1}", daily())))))
                        .delta(Prop::bind(move || SharedString::from(format!("{:+.1}", daily() - props.previous.get()))))
                        .trend(Prop::bind(move || props.counts.with(|c| props.weeks.with(|w| (0..w.len()).map(|i| c.iter().map(|s| s.get(i).copied().unwrap_or(0.0)).sum::<f64>() as f32).collect::<Vec<_>>()))))
                )
                .child(
                    bar_chart().label(copy::DF_LABEL()).series(props.environments).values(props.counts).categories(props.weeks).unit(copy::DF_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { DeployFrequencyChartVariant::Grouped => BarChartVariant::Grouped, DeployFrequencyChartVariant::Stacked => BarChartVariant::Stacked }))
                )
        })
    })
}
