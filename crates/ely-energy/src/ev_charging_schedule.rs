//! 2382 EvChargingSchedule: charging the car: the time it must be ready, the charge to reach, a switch for charging when power is cheap, and the power planned each hour. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, NumberRange, SliderVariant, StackVariant, TimePickerVariant, bar_chart, slider, stack, switch, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EvChargingSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EvChargingScheduleProps {
    /// When the car must be ready.
    #[prop(default)]
    pub ready: Prop<SharedString>,
    /// The charge to reach, in percent.
    #[prop(default)]
    pub target: Prop<f64>,
    /// Charging when power is cheap.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// The power planned each hour, in kW.
    #[prop(default)]
    pub plan: Prop<Vec<f64>>,
    /// A box or with a period.
    #[prop(default)]
    pub variant: Prop<EvChargingScheduleVariant>,
}

/// The looks of [`EvChargingSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EvChargingScheduleVariant {
    /// A box.
    #[default]
    Box,
    /// With a period.
    Period,
}

/// What a [`EvChargingSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EvChargingScheduleEvent {
    /// The ready time changed.
    #[args(time)]
    Ready(String),
    /// The target changed.
    #[args(charge)]
    Target(f64),
    /// Cheap charging was switched.
    #[args(on)]
    Smart(bool),
}

/// charging the car: the time it must be ready, the charge to reach, a switch for charging when power is cheap, and the power planned each hour.
#[component]
pub fn EvChargingSchedule(props: EvChargingScheduleProps, cx: Scope<EvChargingScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    time_picker().label(copy::EV_READY()).value(props.ready)
                        .variant(Prop::bind(move || match props.variant.get() { EvChargingScheduleVariant::Box => TimePickerVariant::Box, EvChargingScheduleVariant::Period => TimePickerVariant::Period }))
                        .on_change(move |v: &String| cx.emit(EvChargingScheduleEvent::Ready(v.clone())))
                )
                .child(
                    slider().label(copy::EV_TARGET()).value(Prop::bind(move || vec![props.target.get()])).range(NumberRange::new(50.0, 100.0, 5.0)).format(copy::EV_PERCENT()).variant(SliderVariant::Bar)
                        .on_change(move |v: &Vec<f64>| if let Some(&x) = v.first() { cx.emit(EvChargingScheduleEvent::Target(x)) })
                )
                .child(
                    switch().label(copy::EV_SMART()).hint(copy::EV_SMART_HINT()).on(copy::EV_ON()).off(copy::EV_OFF()).checked(props.checked).on_change(move |b: &bool| cx.emit(EvChargingScheduleEvent::Smart(*b)))
                )
                .child(
                    bar_chart().label(copy::EV_PLAN()).series(split(copy::EV_SERIES())).values(Prop::bind(move || vec![props.plan.get()])).categories(props.hours).unit(copy::EV_KW()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
