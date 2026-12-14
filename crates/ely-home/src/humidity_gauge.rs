//! 1567 HumidityGauge: the humidity in a room on a gauge, with whether it is too dry, comfortable or too damp. (compose 7fde77d6)

use ely_nsh_base::{CaptionVariant, GaugeChartVariant, StackVariant, caption, gauge_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HumidityGauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HumidityGaugeProps {
    /// The room.
    #[prop(default)]
    pub room: Prop<SharedString>,
    /// The relative humidity, 0 to 100.
    #[prop(default)]
    pub value: Prop<f64>,
    /// An arc or meter.
    #[prop(default)]
    pub variant: Prop<HumidityGaugeVariant>,
}

/// The looks of [`HumidityGauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HumidityGaugeVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// the humidity in a room on a gauge, with whether it is too dry, comfortable or too damp.
#[component]
pub fn HumidityGauge(props: HumidityGaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let band = move || { let v = props.value.get(); SharedString::from(ely_nsh_base::copy::parts(copy::HG_BANDS()).into_iter().nth(if v < 30.0 { 0 } else if v <= 60.0 { 1 } else { 2 }).unwrap_or_default()) };
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(props.room).value(props.value).max(100.0).unit(copy::HG_UNIT()).marks(split(copy::HG_MARKS()))
                        .variant(Prop::bind(move || match props.variant.get() { HumidityGaugeVariant::Arc => GaugeChartVariant::Arc, HumidityGaugeVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    caption().text(Prop::bind(band)).variant(CaptionVariant::Figure)
                )
        })
    })
}
