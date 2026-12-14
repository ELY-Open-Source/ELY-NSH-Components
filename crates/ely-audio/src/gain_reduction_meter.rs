//! 1367 GainReductionMeter: how much gain a dynamics effect takes off: a needle from 0 to -20 dB, the most it took as a figure, and a key to clear that hold. (compose 39f40aa2)

use ely_nsh_base::{AnalogGaugeVariant, ButtonVariant, MonoReadoutVariant, Size, StackVariant, analog_gauge, button, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GainReductionMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GainReductionMeterProps {
    /// The gain taken off now in dB, 0 to 20.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The most taken off since clear in dB.
    #[prop(default)]
    pub hold: Prop<f32>,
    /// Panel or ink face.
    #[prop(default)]
    pub variant: Prop<GainReductionMeterVariant>,
}

/// The looks of [`GainReductionMeter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GainReductionMeterVariant {
    /// A panel face.
    #[default]
    Panel,
    /// An ink face.
    Ink,
}

/// What a [`GainReductionMeter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GainReductionMeterEvent {
    /// The hold was cleared.
    Reset,
}

/// how much gain a dynamics effect takes off: a needle from 0 to -20 dB, the most it took as a figure, and a key to clear that hold.
#[component]
pub fn GainReductionMeter(props: GainReductionMeterProps, cx: Scope<GainReductionMeterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let most = signal(props.hold.get_untracked());
            effect(move || most.set(props.hold.get()));
            stack().variant(StackVariant::Row)
                .child(
                    analog_gauge().label(copy::GR_NEEDLE()).value(Prop::bind(move || -props.value.get())).min(-20.0).max(0.0).labels(split(copy::GR_SCALE())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { GainReductionMeterVariant::Panel => AnalogGaugeVariant::Panel, GainReductionMeterVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            mono_readout().label(copy::GR_HOLD()).value(Prop::bind(move || SharedString::from(format!("{:.1}", -most.get())))).unit(copy::GR_UNIT()).places(5).variant(MonoReadoutVariant::Lcd).size(Size::Small)
                        )
                        .child(
                            button().label(copy::GR_CLEAR()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { most.set(0.0); cx.emit(GainReductionMeterEvent::Reset) })
                        )
                )
        })
    })
}
