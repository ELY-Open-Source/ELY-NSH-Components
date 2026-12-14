//! 1627 OutsideTemp: the air outside the car, with an ice lamp that lights near freezing. (compose eaaaed5c)

use ely_nsh_base::{LedIndicatorVariant, MonoReadoutVariant, StackVariant, led_indicator, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutsideTemp`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutsideTempProps {
    /// The air temperature in °C.
    #[prop(default)]
    pub celsius: Prop<f64>,
    /// An LCD or framed readout.
    #[prop(default)]
    pub variant: Prop<OutsideTempVariant>,
}

/// The looks of [`OutsideTemp`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutsideTempVariant {
    /// An LCD readout.
    #[default]
    Lcd,
    /// A framed readout.
    Frame,
}

/// the air outside the car, with an ice lamp that lights near freezing.
#[component]
pub fn OutsideTemp(props: OutsideTempProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    mono_readout().label(copy::OT_LABEL()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.celsius.get())))).unit(copy::OT_UNIT()).places(5)
                        .variant(Prop::bind(move || match props.variant.get() { OutsideTempVariant::Lcd => MonoReadoutVariant::Lcd, OutsideTempVariant::Frame => MonoReadoutVariant::Frame }))
                )
                .child(
                    led_indicator().label(copy::OT_ICE()).lit(Prop::bind(move || props.celsius.get() <= 3.0)).on(copy::OT_RISK()).off(copy::OT_CLEAR()).variant(LedIndicatorVariant::Accent)
                )
        })
    })
}
