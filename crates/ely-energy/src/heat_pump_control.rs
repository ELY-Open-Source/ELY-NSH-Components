//! 2383 HeatPumpControl: the heat pump: a knob for the temperature, its mode, and the efficiency, outdoor and flow temperatures now. (compose df1b3680)

use ely_nsh_base::{KnobVariant, KpiStripVariant, Size, StackVariant, knob, kpi_strip, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HeatPumpControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HeatPumpControlProps {
    /// The temperature to hold.
    #[prop(default)]
    pub setpoint: Prop<f32>,
    /// Heat, cool, auto or off.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Efficiency, outdoor and flow temperatures.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// Inverse or outline.
    #[prop(default)]
    pub variant: Prop<HeatPumpControlVariant>,
}

/// The looks of [`HeatPumpControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HeatPumpControlVariant {
    /// Inverse.
    #[default]
    Inverse,
    /// Outline.
    Outline,
}

/// What a [`HeatPumpControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HeatPumpControlEvent {
    /// The setpoint changed.
    #[args(temperature)]
    Setpoint(f32),
    /// The mode changed.
    #[args(mode)]
    Mode(u32),
}

/// the heat pump: a knob for the temperature, its mode, and the efficiency, outdoor and flow temperatures now.
#[component]
pub fn HeatPumpControl(props: HeatPumpControlProps, cx: Scope<HeatPumpControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            knob().value(props.setpoint).min(10.0).max(30.0).step(0.5).label(copy::HP_SETPOINT()).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { HeatPumpControlVariant::Inverse => KnobVariant::Inverse, HeatPumpControlVariant::Outline => KnobVariant::Outline }))
                                .on_change(move |v: &f32| cx.emit(HeatPumpControlEvent::Setpoint(*v)))
                        )
                        .child(
                            segmented_control().label(copy::HP_MODE()).items(split(copy::HP_MODES())).value(props.mode).on_change(move |i: &u32| cx.emit(HeatPumpControlEvent::Mode(*i)))
                        )
                )
                .child(
                    kpi_strip().label(copy::HP_READINGS()).items(split(copy::HP_ITEMS())).values(props.readings).variant(KpiStripVariant::Strip)
                )
        })
    })
}
