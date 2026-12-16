//! 0892 QcLeveyJennings: a lab quality control chart: each control run against the mean and the one, two and three standard deviation lines, the mean, deviation and spread, and a warning lamp when a run falls outside three. (compose 7c58d73b)

use ely_nsh_base::{LedIndicatorVariant, LineChartVariant, PanelVariant, StackVariant, kpi_strip, led_indicator, line_chart, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QcLeveyJennings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QcLeveyJenningsProps {
    /// The run labels.
    #[prop(default)]
    pub runs: Prop<Vec<SharedString>>,
    /// Each run's control value.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The target mean.
    #[prop(default)]
    pub mean: Prop<f64>,
    /// The standard deviation.
    #[prop(default)]
    pub sd: Prop<f64>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<QcLeveyJenningsVariant>,
}

/// The looks of [`QcLeveyJennings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QcLeveyJenningsVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// a lab quality control chart: each control run against the mean and the one, two and three standard deviation lines, the mean, deviation and spread, and a warning lamp when a run falls outside three.
#[component]
pub fn QcLeveyJennings(props: QcLeveyJenningsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let out = move || props.values.with(|v| v.iter().filter(|x| (**x - props.mean.get()).abs() > 3.0 * props.sd.get()).count());
            let flat = move |k: f64| props.values.with(|v| vec![props.mean.get() + k * props.sd.get(); v.len()]);
            panel().title(copy::QC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            kpi_strip().label(copy::QC_STATS()).items(split(copy::QC_STAT_NAMES()))
                                .values(Prop::bind(move || { let (m, s) = (props.mean.get(), props.sd.get()); vec![SharedString::from(format!("{m:.2}")), SharedString::from(format!("{s:.2}")), SharedString::from(format!("{:.1}%", if m != 0.0 { s / m * 100.0 } else { 0.0 }))] }))
                        )
                        .child(
                            led_indicator().label(copy::QC_RULE()).lit(Prop::bind(move || out() > 0)).on(copy::QC_BROKEN()).off(copy::QC_OK()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    line_chart().label(copy::QC_CHART()).series(split(copy::QC_SERIES())).ticks(props.runs).unit(props.unit)
                        .values(Prop::bind(move || vec![props.values.get(), flat(0.0), flat(2.0), flat(-2.0), flat(3.0), flat(-3.0)]))
                        .variant(Prop::bind(move || match props.variant.get() { QcLeveyJenningsVariant::Line => LineChartVariant::Line, QcLeveyJenningsVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
