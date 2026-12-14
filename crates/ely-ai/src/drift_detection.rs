//! 2638 DriftDetection: inputs drifting from what the model saw before: the drift score on a dial, each feature's spread then and now, and a lamp once it passes the limit. (compose 56501100)

use ely_nsh_base::{BoxPlotVariant, GaugeChartVariant, LedIndicatorVariant, Size, StackVariant, box_plot, gauge_chart, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DriftDetection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DriftDetectionProps {
    /// The drift score, 0 to 1.
    #[prop(default)]
    pub score: Prop<f64>,
    /// The score that counts as drift.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// Each feature, before and now.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// Each group's samples.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Boxes or points.
    #[prop(default)]
    pub variant: Prop<DriftDetectionVariant>,
}

/// The looks of [`DriftDetection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DriftDetectionVariant {
    /// Boxes.
    #[default]
    Box,
    /// Points.
    Points,
}

/// inputs drifting from what the model saw before: the drift score on a dial, each feature's spread then and now, and a lamp once it passes the limit.
#[component]
pub fn DriftDetection(props: DriftDetectionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::DD_SCORE()).value(props.score).max(1.0).unit(copy::DD_UNIT()).marks(split(copy::DD_ENDS())).variant(GaugeChartVariant::Arc).size(Size::Small)
                        )
                        .child(
                            led_indicator().label(copy::DD_STATE()).lit(Prop::bind(move || props.score.get() >= props.limit.get())).on(copy::DD_DRIFT()).off(copy::DD_STABLE()).variant(LedIndicatorVariant::Accent)
                        )
                )
                .child(
                    box_plot().label(copy::DD_SPREAD()).groups(props.groups).values(props.values).unit(copy::DD_VALUE())
                        .variant(Prop::bind(move || match props.variant.get() { DriftDetectionVariant::Box => BoxPlotVariant::Box, DriftDetectionVariant::Points => BoxPlotVariant::Points }))
                )
        })
    })
}
