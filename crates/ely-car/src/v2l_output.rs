//! 1704 V2lOutput: powering things from the car: a power key, the floor the battery stops at, and the power going out now. (compose eaaaed5c)

use ely_nsh_base::{NumberRange, PanelVariant, SliderVariant, StackVariant, number_display, panel, power_toggle, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`V2lOutput`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct V2lOutputProps {
    /// Output is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The charge it stops at, 10 to 80.
    #[prop(default)]
    pub floor: Prop<f64>,
    /// The power out now, in kW.
    #[prop(default)]
    pub power: Prop<f64>,
    /// A bar or stepped slider.
    #[prop(default)]
    pub variant: Prop<V2lOutputVariant>,
}

/// The looks of [`V2lOutput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum V2lOutputVariant {
    /// A bar.
    #[default]
    Bar,
    /// Steps.
    Steps,
}

/// What a [`V2lOutput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum V2lOutputEvent {
    /// Output was switched.
    #[args(on)]
    Change(bool),
    /// The floor moved.
    #[args(percent)]
    Floor(f64),
}

/// powering things from the car: a power key, the floor the battery stops at, and the power going out now.
#[component]
pub fn V2lOutput(props: V2lOutputProps, cx: Scope<V2lOutputEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::VL_TITLE()).variant(PanelVariant::Ink)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            power_toggle().label(copy::VL_LABEL()).on(copy::VL_ON()).off(copy::VL_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(V2lOutputEvent::Change(*v)))
                        )
                        .child(
                            number_display().label(copy::VL_NOW()).value(props.power).decimals(1).unit(copy::VL_UNIT())
                        )
                )
                .child(
                    slider().label(copy::VL_FLOOR()).format(copy::VL_PERCENT()).value(Prop::bind(move || vec![props.floor.get()])).range(NumberRange::new(10.0, 80.0, 5.0))
                        .variant(Prop::bind(move || match props.variant.get() { V2lOutputVariant::Bar => SliderVariant::Bar, V2lOutputVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| cx.emit(V2lOutputEvent::Floor(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
