//! 1505 ThermostatDial: the thermostat: a dial for the set point, the room temperature now, and the heat, cool, auto or off mode. (compose 7fde77d6)

use ely_nsh_base::{KnobVariant, SegmentDisplayVariant, Size, StackVariant, knob, mode_selector, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ThermostatDial`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ThermostatDialProps {
    /// The set point in °C, 10 to 30.
    #[prop(default)]
    pub target: Prop<f32>,
    /// The room temperature now, as shown.
    #[prop(default)]
    pub current: Prop<SharedString>,
    /// The mode: 0 heat, 1 cool, 2 auto, 3 off.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Outline or inverse dial.
    #[prop(default)]
    pub variant: Prop<ThermostatDialVariant>,
}

/// The looks of [`ThermostatDial`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ThermostatDialVariant {
    /// An outline dial.
    #[default]
    Outline,
    /// An inverse dial.
    Inverse,
}

/// What a [`ThermostatDial`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ThermostatDialEvent {
    /// The set point moved.
    #[args(celsius)]
    Target(f32),
    /// The mode changed.
    #[args(mode)]
    Mode(u32),
}

/// the thermostat: a dial for the set point, the room temperature now, and the heat, cool, auto or off mode.
#[component]
pub fn ThermostatDial(props: ThermostatDialProps, cx: Scope<ThermostatDialEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    knob().label(copy::TH_TARGET()).value(props.target).min(10.0).max(30.0).step(0.5).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { ThermostatDialVariant::Outline => KnobVariant::Outline, ThermostatDialVariant::Inverse => KnobVariant::Inverse }))
                        .on_change(move |v: &f32| cx.emit(ThermostatDialEvent::Target(*v)))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segment_display().label(copy::TH_NOW()).value(props.current).unit(copy::TH_UNIT()).places(4).variant(SegmentDisplayVariant::Lcd)
                        )
                        .child(
                            mode_selector().label(copy::TH_MODE()).modes(split(copy::TH_MODES())).value(props.mode).labels(split(copy::TH_MODE_WORDS())).size(Size::Small).on_change(move |i: &u32| cx.emit(ThermostatDialEvent::Mode(*i)))
                        )
                )
        })
    })
}
