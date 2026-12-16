//! 1744 ScheduledRide: booking a ride for later: the day, the pickup time, a line on how early to book, and a key to schedule it. (compose cd2e5442)

use ely_nsh_base::{ButtonVariant, DatePickerVariant, FieldSetVariant, TimePickerVariant, button, date_picker, field_set, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScheduledRide`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScheduledRideProps {
    /// The day, `2026-12-09`.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// The pickup time, `09:30`.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// Boxed or period time.
    #[prop(default)]
    pub variant: Prop<ScheduledRideVariant>,
}

/// The looks of [`ScheduledRide`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScheduledRideVariant {
    /// Boxed time.
    #[default]
    Box,
    /// Time with AM and PM.
    Period,
}

/// What a [`ScheduledRide`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScheduledRideEvent {
    /// Schedule was pressed: `date time`.
    #[args(at)]
    Schedule(String),
}

/// booking a ride for later: the day, the pickup time, a line on how early to book, and a key to schedule it.
#[component]
pub fn ScheduledRide(props: ScheduledRideProps, cx: Scope<ScheduledRideEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let day = signal(props.date.get_untracked().to_string());
            effect(move || day.set(props.date.get().to_string()));
            let at = signal(props.time.get_untracked().to_string());
            effect(move || at.set(props.time.get().to_string()));
            field_set().legend(copy::SR_TITLE()).note(copy::SR_NOTE()).variant(FieldSetVariant::Frame)
                .child(
                    date_picker().label(copy::SR_DAY()).value(props.date).keys(split(copy::SR_KEYS())).weekdays(split(copy::SR_WEEKDAYS())).months(split(copy::SR_MONTHS())).variant(DatePickerVariant::Single)
                        .on_change(move |v: &String| day.set(v.clone()))
                )
                .child(
                    time_picker().label(copy::SR_TIME()).value(props.time)
                        .variant(Prop::bind(move || match props.variant.get() { ScheduledRideVariant::Box => TimePickerVariant::Box, ScheduledRideVariant::Period => TimePickerVariant::Period }))
                        .on_change(move |v: &String| at.set(v.clone()))
                )
                .child(
                    button().label(copy::SR_SCHEDULE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ScheduledRideEvent::Schedule(format!("{} {}", day.get_untracked(), at.get_untracked()))))
                )
        })
    })
}
