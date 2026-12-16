//! 0921 WorkoutSummary: a finished workout: its kind, duration, distance, energy and average heart rate on a strip, pace per split as bars, heart rate across it as a line, and a key to share. (compose 7c58d73b)

use ely_nsh_base::{BarChartVariant, ButtonVariant, KpiStripVariant, LineChartVariant, PanelVariant, bar_chart, button, kpi_strip, line_chart, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkoutSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkoutSummaryProps {
    /// The workout, `RUN · 09 DEC`.
    #[prop(default)]
    pub kind: Prop<SharedString>,
    /// Duration, distance, energy, average heart rate.
    #[prop(default)]
    pub stats: Prop<Vec<SharedString>>,
    /// The splits.
    #[prop(default)]
    pub splits: Prop<Vec<SharedString>>,
    /// Minutes per km for each split.
    #[prop(default)]
    pub pace: Prop<Vec<f64>>,
    /// Average heart rate for each split.
    #[prop(default)]
    pub hr: Prop<Vec<f64>>,
    /// Strip or ink stats.
    #[prop(default)]
    pub variant: Prop<WorkoutSummaryVariant>,
}

/// The looks of [`WorkoutSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkoutSummaryVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// What a [`WorkoutSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkoutSummaryEvent {
    /// Sharing was asked for.
    Share,
}

/// a finished workout: its kind, duration, distance, energy and average heart rate on a strip, pace per split as bars, heart rate across it as a line, and a key to share.
#[component]
pub fn WorkoutSummary(props: WorkoutSummaryProps, cx: Scope<WorkoutSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(props.kind).variant(PanelVariant::Ruled)
                .child(
                    kpi_strip().label(copy::WK_STATS()).items(Prop::bind(move || ely_nsh_base::copy::parts(copy::WK_FIELDS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).values(props.stats)
                        .variant(Prop::bind(move || match props.variant.get() { WorkoutSummaryVariant::Strip => KpiStripVariant::Strip, WorkoutSummaryVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    bar_chart().label(copy::WK_PACE()).series(vec![SharedString::from(copy::WK_PACE())]).categories(props.splits).values(Prop::bind(move || vec![props.pace.get()])).unit(copy::WK_MIN_KM()).variant(BarChartVariant::Grouped)
                )
                .child(
                    line_chart().label(copy::WK_HR()).series(vec![SharedString::from(copy::WK_HR())]).ticks(props.splits).values(Prop::bind(move || vec![props.hr.get()])).unit(copy::WK_BPM()).variant(LineChartVariant::Area)
                )
                .child(
                    button().label(copy::WK_SHARE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(WorkoutSummaryEvent::Share))
                )
        })
    })
}
