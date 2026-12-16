//! 0982 ScoreReport: a test's result: the score on a gauge, the marks, time taken and rank as figures, the score by topic on a radar, and a key to go over the answers. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, GaugeChartVariant, KpiStripVariant, RadarChartVariant, StackVariant, button, gauge_chart, kpi_strip, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScoreReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScoreReportProps {
    /// The score.
    #[prop(default)]
    pub score: Prop<f64>,
    /// The highest possible score.
    #[prop(default)]
    pub max: Prop<f64>,
    /// Correct answers, time taken and rank.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The topics tested.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// The share right in each topic, 0 to 100.
    #[prop(default)]
    pub marks: Prop<Vec<f64>>,
    /// Arc or meter gauge.
    #[prop(default)]
    pub variant: Prop<ScoreReportVariant>,
}

/// The looks of [`ScoreReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScoreReportVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`ScoreReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScoreReportEvent {
    /// Going over the answers was asked for.
    Review,
}

/// a test's result: the score on a gauge, the marks, time taken and rank as figures, the score by topic on a radar, and a key to go over the answers.
#[component]
pub fn ScoreReport(props: ScoreReportProps, cx: Scope<ScoreReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::SC_SCORE()).value(props.score).max(props.max).unit(copy::SC_UNIT()).marks(split(copy::SC_MARKS()))
                                .variant(Prop::bind(move || match props.variant.get() { ScoreReportVariant::Arc => GaugeChartVariant::Arc, ScoreReportVariant::Meter => GaugeChartVariant::Meter }))
                        )
                        .child(
                            kpi_strip().label(copy::SC_FIGURES()).items(split(copy::SC_ITEMS())).values(props.values).variant(KpiStripVariant::Strip)
                        )
                )
                .child(
                    radar_chart().label(copy::SC_TOPICS()).axes(props.topics).series(vec![SharedString::from(copy::SC_SERIES())]).values(Prop::bind(move || vec![props.marks.get()])).variant(RadarChartVariant::Filled)
                )
                .child(
                    button().label(copy::SC_REVIEW()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ScoreReportEvent::Review))
                )
        })
    })
}
