//! 1675 SteeringHeat: the heated wheel: a rocker to switch it, the level, and lamps that show the warmth. (compose eaaaed5c)

use ely_nsh_base::{LedBarVariant, RockerSwitchVariant, Size, StackVariant, led_bar, rocker_switch, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SteeringHeat`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SteeringHeatProps {
    /// The heat is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The level: 0 low, 1 high.
    #[prop(default)]
    pub level: Prop<u32>,
    /// An accent or ink rocker.
    #[prop(default)]
    pub variant: Prop<SteeringHeatVariant>,
}

/// The looks of [`SteeringHeat`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SteeringHeatVariant {
    /// An accent rocker.
    #[default]
    Accent,
    /// An ink rocker.
    Ink,
}

/// What a [`SteeringHeat`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SteeringHeatEvent {
    /// The heat was switched.
    #[args(on)]
    Change(bool),
    /// Another level was chosen.
    #[args(level)]
    Level(u32),
}

/// the heated wheel: a rocker to switch it, the level, and lamps that show the warmth.
#[component]
pub fn SteeringHeat(props: SteeringHeatProps, cx: Scope<SteeringHeatEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    rocker_switch().label(copy::SW_LABEL()).on(copy::SW_ON()).off(copy::SW_OFF()).checked(props.checked)
                        .variant(Prop::bind(move || match props.variant.get() { SteeringHeatVariant::Accent => RockerSwitchVariant::Accent, SteeringHeatVariant::Ink => RockerSwitchVariant::Ink }))
                        .on_change(move |v: &bool| cx.emit(SteeringHeatEvent::Change(*v)))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segmented_control().label(copy::SW_LEVEL()).items(split(copy::SW_LEVELS())).value(props.level).size(Size::Small).on_change(move |i: &u32| cx.emit(SteeringHeatEvent::Level(*i)))
                        )
                        .child(
                            led_bar().label(copy::SW_WARMTH()).value(Prop::bind(move || if props.checked.get() { (props.level.get() + 1) as f32 / 2.0 } else { 0.0 })).readout(copy::SW_PERCENT()).segments(6).variant(LedBarVariant::Dot).size(Size::Small)
                        )
                )
        })
    })
}
