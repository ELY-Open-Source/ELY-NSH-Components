//! 1624 CruiseControl: cruise control: a power key, the set speed to step, and the gap to the car ahead. (compose eaaaed5c)

use ely_nsh_base::{NumberFieldVariant, NumberRange, SegmentedControlVariant, Size, StackVariant, number_field, power_toggle, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CruiseControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CruiseControlProps {
    /// Cruise is on.
    #[prop(default)]
    pub running: Prop<bool>,
    /// The set speed.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// The gap, 0 nearest.
    #[prop(default)]
    pub gap: Prop<u32>,
    /// Outline or solid gap keys.
    #[prop(default)]
    pub variant: Prop<CruiseControlVariant>,
}

/// The looks of [`CruiseControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CruiseControlVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`CruiseControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CruiseControlEvent {
    /// Cruise was switched.
    #[args(on)]
    Run(bool),
    /// The set speed was stepped.
    #[args(speed)]
    Set(f64),
    /// Another gap was chosen.
    #[args(gap)]
    Gap(u32),
}

/// cruise control: a power key, the set speed to step, and the gap to the car ahead.
#[component]
pub fn CruiseControl(props: CruiseControlProps, cx: Scope<CruiseControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    power_toggle().label(copy::CR_LABEL()).on(copy::CR_ON()).off(copy::CR_OFF()).checked(props.running).on_change(move |v: &bool| cx.emit(CruiseControlEvent::Run(*v)))
                )
                .child(
                    number_field().label(copy::CR_SET()).value(props.speed).range(NumberRange::new(30.0, 180.0, 5.0)).units(split(copy::CR_UNIT())).variant(NumberFieldVariant::Stepper)
                        .on_change(move |v: &f64| cx.emit(CruiseControlEvent::Set(*v)))
                )
                .child(
                    segmented_control().label(copy::CR_GAP()).items(split(copy::CR_GAPS())).value(props.gap).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CruiseControlVariant::Outline => SegmentedControlVariant::Outline, CruiseControlVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(CruiseControlEvent::Gap(*i)))
                )
        })
    })
}
