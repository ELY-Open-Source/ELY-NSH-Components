//! 2368 ForecastErrorChart: forecast error: the mean absolute error, its percentage and the bias, and the forecast against the outturn interval by interval. (compose df1b3680)

use ely_nsh_base::{KpiStripVariant, LineChartVariant, StackVariant, kpi_strip, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ForecastErrorChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ForecastErrorChartProps {
    /// MAE, MAPE and bias.
    #[prop(default)]
    pub scores: Prop<Vec<SharedString>>,
    /// The intervals.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The forecast each interval.
    #[prop(default)]
    pub forecast: Prop<Vec<f64>>,
    /// The outturn each interval.
    #[prop(default)]
    pub outturn: Prop<Vec<f64>>,
    /// Ink or a strip.
    #[prop(default)]
    pub variant: Prop<ForecastErrorChartVariant>,
}

/// The looks of [`ForecastErrorChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ForecastErrorChartVariant {
    /// Ink.
    #[default]
    Ink,
    /// A strip.
    Strip,
}

/// forecast error: the mean absolute error, its percentage and the bias, and the forecast against the outturn interval by interval.
#[component]
pub fn ForecastErrorChart(props: ForecastErrorChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::FE_SCORES()).items(split(copy::FE_ITEMS())).values(props.scores)
                        .variant(Prop::bind(move || match props.variant.get() { ForecastErrorChartVariant::Ink => KpiStripVariant::Ink, ForecastErrorChartVariant::Strip => KpiStripVariant::Strip }))
                )
                .child(
                    line_chart().label(copy::FE_TITLE()).series(split(copy::FE_SERIES())).values(Prop::bind(move || vec![props.forecast.get(), props.outturn.get(), props.forecast.with(|f| f.iter().zip(props.outturn.get()).map(|(a, b)| b - a).collect::<Vec<_>>())])).ticks(props.ticks).unit(copy::FE_MW()).variant(LineChartVariant::Line)
                )
        })
    })
}
