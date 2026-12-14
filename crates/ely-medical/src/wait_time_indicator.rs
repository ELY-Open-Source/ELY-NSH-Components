//! 0844 WaitTimeIndicator: how long the wait is: a meter of the expected minutes, how many are ahead, and how long ago the estimate was made. (compose 3d84b62d)

use ely_nsh_base::{GaugeChartVariant, RelativeTimeVariant, Size, StackVariant, gauge_chart, number_display, relative_time, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaitTimeIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaitTimeIndicatorProps {
    /// The expected wait in minutes.
    #[prop(default)]
    pub minutes: Prop<f64>,
    /// Patients ahead.
    #[prop(default)]
    pub ahead: Prop<u32>,
    /// When it was estimated, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub updated: Prop<f64>,
    /// Arc or meter.
    #[prop(default)]
    pub variant: Prop<WaitTimeIndicatorVariant>,
    /// The dial's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`WaitTimeIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaitTimeIndicatorVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// how long the wait is: a meter of the expected minutes, how many are ahead, and how long ago the estimate was made.
#[component]
pub fn WaitTimeIndicator(props: WaitTimeIndicatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::WT_WAIT()).value(props.minutes).max(120.0).unit(copy::WT_MIN()).marks(split(copy::WT_MARKS())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { WaitTimeIndicatorVariant::Arc => GaugeChartVariant::Arc, WaitTimeIndicatorVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::WT_AHEAD()).value(Prop::bind(move || props.ahead.get() as f64))
                        )
                        .child(
                            relative_time().time(props.updated).label(copy::WT_UPDATED()).units(split(copy::WT_AGO())).variant(RelativeTimeVariant::Stamp)
                        )
                )
        })
    })
}
