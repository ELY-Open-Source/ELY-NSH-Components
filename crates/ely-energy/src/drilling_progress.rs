//! 2397 DrillingProgress: drilling a well: the hole section reached, the bit depth now, and the depth drilled against the plan by day. (compose df1b3680)

use ely_nsh_base::{LineChartVariant, MonoReadoutVariant, StackVariant, StepIndicatorVariant, line_chart, mono_readout, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DrillingProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrillingProgressProps {
    /// The hole section reached.
    #[prop(default)]
    pub section: Prop<u32>,
    /// The bit depth now.
    #[prop(default)]
    pub depth: Prop<SharedString>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Planned and actual depth, one value per day.
    #[prop(default)]
    pub depths: Prop<Vec<Vec<f64>>>,
    /// Stops or numbers.
    #[prop(default)]
    pub variant: Prop<DrillingProgressVariant>,
}

/// The looks of [`DrillingProgress`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DrillingProgressVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbers.
    Numbered,
}

/// drilling a well: the hole section reached, the bit depth now, and the depth drilled against the plan by day.
#[component]
pub fn DrillingProgress(props: DrillingProgressProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(split(copy::DP_SECTIONS())).value(props.section).step_label(copy::DP_STEP()).complete(copy::DP_COMPLETE()).current(copy::DP_CURRENT()).upcoming(copy::DP_UPCOMING())
                        .variant(Prop::bind(move || match props.variant.get() { DrillingProgressVariant::Stops => StepIndicatorVariant::Stops, DrillingProgressVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    mono_readout().label(copy::DP_DEPTH()).value(props.depth).unit(copy::DP_M()).places(6).variant(MonoReadoutVariant::Lcd)
                )
                .child(
                    line_chart().label(copy::DP_TITLE()).series(split(copy::DP_SERIES())).values(props.depths).ticks(props.days).unit(copy::DP_M()).variant(LineChartVariant::Line)
                )
        })
    })
}
