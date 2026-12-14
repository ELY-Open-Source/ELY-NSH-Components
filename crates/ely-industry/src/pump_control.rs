//! 2189 PumpControl: a pump's faceplate: whether it runs, its run hours, a power switch, and a knob for its speed. (compose 0b56c0d9)

use ely_nsh_base::{HeadingVariant, KnobVariant, LedIndicatorVariant, Size, StackVariant, heading, knob, led_indicator, mono_readout, power_toggle, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PumpControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PumpControlProps {
    /// The pump.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Whether it runs.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Speed, 0 to 100 percent.
    #[prop(default)]
    pub speed: Prop<f32>,
    /// Run hours.
    #[prop(default)]
    pub hours: Prop<f64>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<PumpControlVariant>,
}

/// The looks of [`PumpControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PumpControlVariant {
    /// An outline knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`PumpControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PumpControlEvent {
    /// Start or stop was asked for.
    #[args(running)]
    Run(bool),
    /// The speed was set.
    #[args(speed)]
    Speed(f32),
}

/// a pump's faceplate: whether it runs, its run hours, a power switch, and a knob for its speed.
#[component]
pub fn PumpControl(props: PumpControlProps, cx: Scope<PumpControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            led_indicator().label(copy::PU_STATE()).lit(props.running).on(copy::PU_RUNNING()).off(copy::PU_STOPPED()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    mono_readout().label(copy::PU_HOURS()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.hours.get())))).unit(copy::PU_HOUR_UNIT()).places(6u32).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            power_toggle().label(copy::PU_POWER()).on(copy::PU_ON()).off(copy::PU_OFF()).checked(props.running).on_change(move |v: &bool| cx.emit(PumpControlEvent::Run(*v)))
                        )
                        .child(
                            knob().label(copy::PU_SPEED()).value(props.speed).min(0.0).max(100.0).step(1.0)
                                .variant(Prop::bind(move || match props.variant.get() { PumpControlVariant::Outline => KnobVariant::Outline, PumpControlVariant::Inverse => KnobVariant::Inverse }))
                                .on_change(move |v: &f32| cx.emit(PumpControlEvent::Speed(*v)))
                        )
                )
        })
    })
}
