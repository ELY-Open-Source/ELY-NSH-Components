//! 0928 HealthTrendsDashboard: health trends at a glance: the period picked, goals met this period against the last on a radar, and each tracked reading as a small trace in a grid. (compose 7c58d73b)

use ely_nsh_base::{RadarChartVariant, SparklineVariant, StackVariant, radar_chart, segmented_control, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HealthTrendsDashboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HealthTrendsDashboardProps {
    /// The tracked readings.
    #[prop(default)]
    pub metrics: Prop<Vec<SharedString>>,
    /// Each reading's values over the period.
    #[prop(default)]
    pub series: Prop<Vec<Vec<f64>>>,
    /// Each reading's unit.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Goals met per area, this period then the last.
    #[prop(default)]
    pub scores: Prop<Vec<Vec<f64>>>,
    /// Filled or outline radar.
    #[prop(default)]
    pub variant: Prop<HealthTrendsDashboardVariant>,
}

/// The looks of [`HealthTrendsDashboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HealthTrendsDashboardVariant {
    /// A filled radar.
    #[default]
    Filled,
    /// An outline radar.
    Outline,
}

/// What a [`HealthTrendsDashboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HealthTrendsDashboardEvent {
    /// A period was picked.
    #[args(period)]
    Period(u32),
}

/// health trends at a glance: the period picked, goals met this period against the last on a radar, and each tracked reading as a small trace in a grid.
#[component]
pub fn HealthTrendsDashboard(props: HealthTrendsDashboardProps, cx: Scope<HealthTrendsDashboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let period = signal(0u32);
            let grid = dynamic(move || stack().variant(StackVariant::Grid).columns(2)
              .children(props.metrics.get().into_iter().enumerate().map(|(i, m)| sparkline().label(m).values(props.series.with(|s| s.get(i).cloned().unwrap_or_default())).unit(props.units.with(|u| u.get(i).cloned().unwrap_or_default())).variant(SparklineVariant::Line)))
              .into_element());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::HT_PERIOD()).items(split(copy::HT_PERIODS())).value(Prop::bind(move || period.get())).on_change(move |i: &u32| { period.set(*i); cx.emit(HealthTrendsDashboardEvent::Period(*i)) })
                )
                .child(
                    radar_chart().label(copy::HT_GOALS()).axes(split(copy::HT_AXES())).series(split(copy::HT_SERIES())).values(props.scores)
                        .variant(Prop::bind(move || match props.variant.get() { HealthTrendsDashboardVariant::Filled => RadarChartVariant::Filled, HealthTrendsDashboardVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    grid
                )
        })
    })
}
