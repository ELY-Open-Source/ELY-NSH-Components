//! 1566 Co2Gauge: the CO2 in a room on a dial from 400 to 2000 ppm, with a lamp that asks for air past 1000. (compose 7fde77d6)

use ely_nsh_base::{AnalogGaugeVariant, LedIndicatorVariant, StackVariant, analog_gauge, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Co2Gauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct Co2GaugeProps {
    /// The room.
    #[prop(default)]
    pub room: Prop<SharedString>,
    /// The CO2 reading in ppm.
    #[prop(default)]
    pub ppm: Prop<f32>,
    /// A panel or ink dial.
    #[prop(default)]
    pub variant: Prop<Co2GaugeVariant>,
}

/// The looks of [`Co2Gauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum Co2GaugeVariant {
    /// A panel dial.
    #[default]
    Panel,
    /// An ink dial.
    Ink,
}

/// the CO2 in a room on a dial from 400 to 2000 ppm, with a lamp that asks for air past 1000.
#[component]
pub fn Co2Gauge(props: Co2GaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    analog_gauge().label(props.room).value(props.ppm).min(400.0).max(2000.0).labels(split(copy::CO_GAUGE()))
                        .variant(Prop::bind(move || match props.variant.get() { Co2GaugeVariant::Panel => AnalogGaugeVariant::Panel, Co2GaugeVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    led_indicator().label(copy::CO_AIR()).lit(Prop::bind(move || props.ppm.get() > 1000.0)).on(copy::CO_OPEN()).off(copy::CO_FINE()).variant(LedIndicatorVariant::Signal)
                )
        })
    })
}
