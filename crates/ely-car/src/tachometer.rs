//! 1616 Tachometer: the engine speed on a needle gauge in thousands, with shift lamps that fill toward the redline. (compose eaaaed5c)

use ely_nsh_base::{AnalogGaugeVariant, LedBarVariant, Size, StackVariant, analog_gauge, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Tachometer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TachometerProps {
    /// The engine speed in rpm.
    #[prop(default)]
    pub rpm: Prop<f32>,
    /// The redline in rpm.
    #[prop(default)]
    pub redline: Prop<f32>,
    /// A panel or ink gauge.
    #[prop(default)]
    pub variant: Prop<TachometerVariant>,
}

/// The looks of [`Tachometer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TachometerVariant {
    /// A panel gauge.
    #[default]
    Panel,
    /// An ink gauge.
    Ink,
}

/// the engine speed on a needle gauge in thousands, with shift lamps that fill toward the redline.
#[component]
pub fn Tachometer(props: TachometerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    analog_gauge().label(copy::TC_LABEL()).value(Prop::bind(move || props.rpm.get() / 1000.0)).min(0.0).max(Prop::bind(move || (props.redline.get() / 1000.0).ceil() + 1.0)).labels(split(copy::TC_WORDS())).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { TachometerVariant::Panel => AnalogGaugeVariant::Panel, TachometerVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    led_bar().label(copy::TC_SHIFT()).value(Prop::bind(move || (props.rpm.get() / props.redline.get().max(1.0)).min(1.0))).readout(copy::TC_PERCENT()).segments(10).variant(LedBarVariant::Block)
                )
        })
    })
}
