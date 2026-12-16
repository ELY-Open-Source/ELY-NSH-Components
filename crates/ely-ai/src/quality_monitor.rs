//! 2637 QualityMonitor: answer quality in production: today's groundedness, helpfulness and safety, and each score by day against its floor. (compose 20975926)

use ely_nsh_base::{KpiStripVariant, LedIndicatorVariant, LineChartVariant, Size, StackVariant, kpi_strip, led_indicator, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QualityMonitor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QualityMonitorProps {
    /// Today's groundedness, helpfulness and safety.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Each metric's score by day.
    #[prop(default)]
    pub scores: Prop<Vec<Vec<f64>>>,
    /// The lowest score allowed.
    #[prop(default)]
    pub floor: Prop<f64>,
    /// A line or an area.
    #[prop(default)]
    pub variant: Prop<QualityMonitorVariant>,
}

/// The looks of [`QualityMonitor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QualityMonitorVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// answer quality in production: today's groundedness, helpfulness and safety, and each score by day against its floor.
#[component]
pub fn QualityMonitor(props: QualityMonitorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let low = move || { let f = props.floor.get(); props.scores.with(|s| s.iter().any(|m| m.last().is_some_and(|&v| v < f))) };
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::QM_TODAY()).items(split(copy::QM_METRICS())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    line_chart().label(copy::QM_CHART()).series(split(copy::QM_METRICS())).ticks(props.days).unit(copy::QM_UNIT()).values(props.scores)
                        .variant(Prop::bind(move || match props.variant.get() { QualityMonitorVariant::Line => LineChartVariant::Line, QualityMonitorVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    led_indicator().label(copy::QM_FLOOR()).lit(Prop::bind(low)).on(copy::QM_BELOW()).off(copy::QM_ABOVE()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                )
        })
    })
}
