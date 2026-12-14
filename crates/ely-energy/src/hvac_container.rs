//! 2346 HvacContainer: container climate: a switch for the HVAC, the temperature to hold, and the temperatures and humidity inside and out. (compose df1b3680)

use ely_nsh_base::{KpiStripVariant, NumberFieldVariant, NumberRange, StackVariant, SwitchVariant, kpi_strip, number_field, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HvacContainer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HvacContainerProps {
    /// The HVAC runs.
    #[prop(default)]
    pub running: Prop<bool>,
    /// The temperature to hold.
    #[prop(default)]
    pub setpoint: Prop<f64>,
    /// Inside, outside and humidity.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// A fill or a dot switch.
    #[prop(default)]
    pub variant: Prop<HvacContainerVariant>,
}

/// The looks of [`HvacContainer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HvacContainerVariant {
    /// A fill switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`HvacContainer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HvacContainerEvent {
    /// The HVAC was switched.
    #[args(run)]
    Run(bool),
    /// The setpoint changed.
    #[args(temperature)]
    Setpoint(f64),
}

/// container climate: a switch for the HVAC, the temperature to hold, and the temperatures and humidity inside and out.
#[component]
pub fn HvacContainer(props: HvacContainerProps, cx: Scope<HvacContainerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::HC_RUN()).on(copy::HC_ON()).off(copy::HC_OFF()).checked(props.running)
                        .variant(Prop::bind(move || match props.variant.get() { HvacContainerVariant::Fill => SwitchVariant::Fill, HvacContainerVariant::Dot => SwitchVariant::Dot }))
                        .on_change(move |b: &bool| cx.emit(HvacContainerEvent::Run(*b)))
                )
                .child(
                    number_field().label(copy::HC_SETPOINT()).value(props.setpoint).range(NumberRange::new(15.0, 30.0, 0.5)).units(vec![SharedString::from(copy::HC_DEGREES())]).variant(NumberFieldVariant::Stepper)
                        .on_change(move |v: &f64| cx.emit(HvacContainerEvent::Setpoint(*v)))
                )
                .child(
                    kpi_strip().label(copy::HC_READINGS()).items(split(copy::HC_ITEMS())).values(props.readings).variant(KpiStripVariant::Strip)
                )
        })
    })
}
