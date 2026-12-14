//! 1693 ChargeSchedule: scheduled charging: a switch, the time to start and the time to be ready, and the days it runs. (compose eaaaed5c)

use ely_nsh_base::{Size, StackVariant, TimePickerVariant, chip_select, stack, switch, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargeSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargeScheduleProps {
    /// The schedule is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The start time, 23:30.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// The ready time, 07:00.
    #[prop(default)]
    pub ready: Prop<SharedString>,
    /// The days it runs.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Box or period time keys.
    #[prop(default)]
    pub variant: Prop<ChargeScheduleVariant>,
}

/// The looks of [`ChargeSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargeScheduleVariant {
    /// Box keys.
    #[default]
    Box,
    /// Period keys.
    Period,
}

/// What a [`ChargeSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargeScheduleEvent {
    /// The schedule was switched.
    #[args(on)]
    Change(bool),
    /// The start time changed.
    #[args(time)]
    Start(String),
    /// The ready time changed.
    #[args(time)]
    Ready(String),
    /// The days changed.
    #[args(days)]
    Days(Vec<String>),
}

/// scheduled charging: a switch, the time to start and the time to be ready, and the days it runs.
#[component]
pub fn ChargeSchedule(props: ChargeScheduleProps, cx: Scope<ChargeScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look = move || match props.variant.get() { ChargeScheduleVariant::Box => TimePickerVariant::Box, ChargeScheduleVariant::Period => TimePickerVariant::Period };
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::CH_LABEL()).on(copy::CH_ON()).off(copy::CH_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(ChargeScheduleEvent::Change(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            time_picker().label(copy::CH_START()).value(props.start).variant(Prop::bind(look)).on_change(move |t: &String| cx.emit(ChargeScheduleEvent::Start(t.clone())))
                        )
                        .child(
                            time_picker().label(copy::CH_READY()).value(props.ready).variant(Prop::bind(look)).on_change(move |t: &String| cx.emit(ChargeScheduleEvent::Ready(t.clone())))
                        )
                )
                .child(
                    chip_select().label(copy::CH_DAYS()).items(split(copy::CH_WEEKDAYS())).value(props.days).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(ChargeScheduleEvent::Days(v.clone())))
                )
        })
    })
}
