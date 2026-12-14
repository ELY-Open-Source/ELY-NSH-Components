//! 2310 ReserveMargin: spinning reserve: the reserve on a dial against twice the requirement, a lamp while it covers the requirement, and its trend. (compose df1b3680)

use ely_nsh_base::{GaugeChartVariant, LedIndicatorVariant, SparklineVariant, StackVariant, gauge_chart, led_indicator, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReserveMargin`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReserveMarginProps {
    /// The reserve.
    #[prop(default)]
    pub reserve: Prop<f64>,
    /// The reserve required.
    #[prop(default)]
    pub required: Prop<f64>,
    /// The reserve over the day.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<ReserveMarginVariant>,
}

/// The looks of [`ReserveMargin`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReserveMarginVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// spinning reserve: the reserve on a dial against twice the requirement, a lamp while it covers the requirement, and its trend.
#[component]
pub fn ReserveMargin(props: ReserveMarginProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::RM_TITLE()).value(props.reserve).max(Prop::bind(move || props.required.get() * 2.0)).unit(copy::RM_MW()).marks(split(copy::RM_MARKS()))
                        .variant(Prop::bind(move || match props.variant.get() { ReserveMarginVariant::Arc => GaugeChartVariant::Arc, ReserveMarginVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    led_indicator().label(copy::RM_STATE()).lit(Prop::bind(move || props.reserve.get() >= props.required.get())).on(copy::RM_ADEQUATE()).off(copy::RM_SHORT()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    sparkline().label(copy::RM_TREND()).values(props.trend).unit(copy::RM_MW()).variant(SparklineVariant::Bars)
                )
        })
    })
}
