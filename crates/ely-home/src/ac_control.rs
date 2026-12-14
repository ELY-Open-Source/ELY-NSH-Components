//! 1506 AcControl: the air conditioner: a power rocker, the mode, the fan speed, and the set point to scrub. (compose 7fde77d6)

use ely_nsh_base::{NumberRange, RockerSwitchVariant, Size, StackVariant, rocker_switch, scrubbable_number, segmented_control, stack, stepped_knob};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AcControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AcControlProps {
    /// The unit is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The set point in °C, 16 to 30.
    #[prop(default)]
    pub target: Prop<f64>,
    /// Accent or ink rocker.
    #[prop(default)]
    pub variant: Prop<AcControlVariant>,
}

/// The looks of [`AcControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AcControlVariant {
    /// An accent rocker.
    #[default]
    Accent,
    /// An ink rocker.
    Ink,
}

/// What a [`AcControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AcControlEvent {
    /// The unit was switched.
    #[args(on)]
    Power(bool),
    /// The mode changed: 0 cool, 1 dry, 2 fan, 3 heat.
    #[args(mode)]
    Mode(u32),
    /// The fan speed changed: 0 auto, then low to high.
    #[args(speed)]
    Fan(u32),
    /// The set point moved.
    #[args(celsius)]
    Target(f64),
}

/// the air conditioner: a power rocker, the mode, the fan speed, and the set point to scrub.
#[component]
pub fn AcControl(props: AcControlProps, cx: Scope<AcControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    rocker_switch().label(copy::AC_POWER()).on(copy::AC_ON()).off(copy::AC_OFF()).checked(props.checked)
                        .variant(Prop::bind(move || match props.variant.get() { AcControlVariant::Accent => RockerSwitchVariant::Accent, AcControlVariant::Ink => RockerSwitchVariant::Ink }))
                        .on_change(move |v: &bool| cx.emit(AcControlEvent::Power(*v)))
                )
                .child(
                    segmented_control().label(copy::AC_MODE()).items(split(copy::AC_MODES())).value(0).size(Size::Small).on_change(move |i: &u32| cx.emit(AcControlEvent::Mode(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            stepped_knob().label(copy::AC_FAN()).positions(split(copy::AC_SPEEDS())).value(0).size(Size::Small).on_change(move |i: &u32| cx.emit(AcControlEvent::Fan(*i)))
                        )
                        .child(
                            scrubbable_number().label(copy::AC_TARGET()).hint(copy::AC_HINT()).value(props.target).range(NumberRange::new(16.0, 30.0, 0.5)).format(copy::AC_DEGREES()).on_change(move |v: &f64| cx.emit(AcControlEvent::Target(*v)))
                        )
                )
        })
    })
}
