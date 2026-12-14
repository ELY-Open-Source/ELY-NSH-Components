//! 0753 DemandForecastChart: past demand and the forecast ahead as traces over the weeks, the horizon picked on a segment, with the forecast's error and bias as readings. (compose ad5a89da)

use ely_nsh_base::{KpiStripVariant, LineChartVariant, Size, StackVariant, kpi_strip, line_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DemandForecastChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DemandForecastChartProps {
    /// The weeks, past then ahead.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Units sold each past week.
    #[prop(default)]
    pub actual: Prop<Vec<f64>>,
    /// Units forecast each week.
    #[prop(default)]
    pub forecast: Prop<Vec<f64>>,
    /// Error, bias and next week's forecast.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<DemandForecastChartVariant>,
}

/// The looks of [`DemandForecastChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DemandForecastChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// past demand and the forecast ahead as traces over the weeks, the horizon picked on a segment, with the forecast's error and bias as readings.
#[component]
pub fn DemandForecastChart(props: DemandForecastChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let horizon = signal(1u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ahead = move || props.forecast.with(|f| f.len()).saturating_sub(props.actual.with(|a| a.len()));
            let keep = move || props.actual.with(|a| a.len()) + ahead().min(((horizon.get() + 1) * 4) as usize);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::DF_READINGS()).items(split(copy::DF_NAMES())).values(props.values).variant(KpiStripVariant::Ink)
                )
                .child(
                    segmented_control().label(copy::DF_HORIZON()).items(split(copy::DF_HORIZONS())).value(Prop::bind(move || horizon.get())).size(Size::Small).on_change(move |i: &u32| horizon.set(*i))
                )
                .child(
                    line_chart().label(copy::DF_CHART()).series(split(copy::DF_SERIES())).unit(copy::DF_UNIT())
                        .ticks(Prop::bind(move || props.ticks.get().into_iter().take(keep()).collect::<Vec<_>>()))
                        .values(Prop::bind(move || vec![props.actual.get(), props.forecast.get().into_iter().take(keep()).collect::<Vec<_>>()]))
                        .variant(Prop::bind(move || match props.variant.get() { DemandForecastChartVariant::Line => LineChartVariant::Line, DemandForecastChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
