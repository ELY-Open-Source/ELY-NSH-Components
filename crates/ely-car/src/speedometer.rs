//! 1615 Speedometer: the road speed on a dial that sweeps to each reading, with the same speed in digits under it. (compose eaaaed5c)

use ely_nsh_base::{GaugeChartVariant, SegmentDisplayVariant, Size, StackVariant, gauge_chart, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Speedometer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpeedometerProps {
    /// The speed.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// The top of the dial.
    #[prop(default)]
    pub max: Prop<f64>,
    /// An arc or meter dial.
    #[prop(default)]
    pub variant: Prop<SpeedometerVariant>,
}

/// The looks of [`Speedometer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpeedometerVariant {
    /// An arc dial.
    #[default]
    Arc,
    /// A meter dial.
    Meter,
}

/// the road speed on a dial that sweeps to each reading, with the same speed in digits under it.
#[component]
pub fn Speedometer(props: SpeedometerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::SP_LABEL()).value(props.speed).max(props.max).unit(copy::SP_UNIT()).marks(split(copy::SP_MARKS())).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { SpeedometerVariant::Arc => GaugeChartVariant::Arc, SpeedometerVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    segment_display().label(copy::SP_DIGITAL()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.speed.get())))).unit(copy::SP_UNIT()).places(3).variant(SegmentDisplayVariant::Lcd)
                )
        })
    })
}
