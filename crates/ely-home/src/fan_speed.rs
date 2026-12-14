//! 1507 FanSpeed: a fan: the speed on a stepped knob, and a chip to swing it side to side. (compose 7fde77d6)

use ely_nsh_base::{Size, StackVariant, SteppedKnobVariant, ToggleChipVariant, stack, stepped_knob, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FanSpeed`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FanSpeedProps {
    /// The speed: 0 off, then low to high.
    #[prop(default)]
    pub speed: Prop<u32>,
    /// The fan swings.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<FanSpeedVariant>,
}

/// The looks of [`FanSpeed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FanSpeedVariant {
    /// An outline knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`FanSpeed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FanSpeedEvent {
    /// The speed changed.
    #[args(speed)]
    Speed(u32),
    /// Swinging was switched.
    #[args(on)]
    Swing(bool),
}

/// a fan: the speed on a stepped knob, and a chip to swing it side to side.
#[component]
pub fn FanSpeed(props: FanSpeedProps, cx: Scope<FanSpeedEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    stepped_knob().label(copy::FS_LABEL()).positions(split(copy::FS_SPEEDS())).value(props.speed)
                        .variant(Prop::bind(move || match props.variant.get() { FanSpeedVariant::Outline => SteppedKnobVariant::Outline, FanSpeedVariant::Inverse => SteppedKnobVariant::Inverse }))
                        .on_change(move |i: &u32| cx.emit(FanSpeedEvent::Speed(*i)))
                )
                .child(
                    toggle_chip().label(copy::FS_SWING()).pressed(props.pressed).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(FanSpeedEvent::Swing(*v)))
                )
        })
    })
}
