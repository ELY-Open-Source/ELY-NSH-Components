//! 2615 ScheduleTrigger: running a workflow on a schedule: how often, the time of day, the weekdays, and the next runs it will make. (compose 56501100)

use ely_nsh_base::{ListVariant, Size, StackVariant, TimePickerVariant, chip_select, list, segmented_control, stack, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScheduleTrigger`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScheduleTriggerProps {
    /// The time of day.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The weekdays it runs.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// The next runs.
    #[prop(default)]
    pub next: Prop<Vec<SharedString>>,
    /// A box or a period.
    #[prop(default)]
    pub variant: Prop<ScheduleTriggerVariant>,
}

/// The looks of [`ScheduleTrigger`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScheduleTriggerVariant {
    /// A box.
    #[default]
    Box,
    /// A period.
    Period,
}

/// What a [`ScheduleTrigger`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScheduleTriggerEvent {
    /// The schedule changed.
    #[args(every, time, days)]
    Change(u32, String, Vec<String>),
}

/// running a workflow on a schedule: how often, the time of day, the weekdays, and the next runs it will make.
#[component]
pub fn ScheduleTrigger(props: ScheduleTriggerProps, cx: Scope<ScheduleTriggerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let every = signal(1u32);
            let time = signal(props.time.get_untracked().to_string());
            effect(move || time.set(props.time.get().to_string()));
            let days = signal(props.days.get_untracked().iter().map(|d| d.to_string()).collect::<Vec<String>>());
            effect(move || days.set(props.days.get().iter().map(|d| d.to_string()).collect::<Vec<String>>()));
            let send = move || cx.emit(ScheduleTriggerEvent::Change(every.get_untracked(), time.get_untracked(), days.get_untracked()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::ST_EVERY()).items(split(copy::ST_PERIODS())).value(Prop::bind(move || every.get())).size(Size::Small).on_change(move |i: &u32| { every.set(*i); send() })
                )
                .child(
                    time_picker().label(copy::ST_TIME()).value(Prop::bind(move || SharedString::from(time.get())))
                        .variant(Prop::bind(move || match props.variant.get() { ScheduleTriggerVariant::Box => TimePickerVariant::Box, ScheduleTriggerVariant::Period => TimePickerVariant::Period }))
                        .on_change(move |v: &String| { time.set(v.clone()); send() })
                )
                .child(
                    chip_select().label(copy::ST_DAYS()).items(split(copy::ST_WEEKDAYS())).size(Size::Small)
                        .value(Prop::bind(move || days.with(|d| d.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| { days.set(v.clone()); send() })
                )
                .child(
                    list().label(copy::ST_NEXT()).items(props.next).empty(copy::ST_NONE()).variant(ListVariant::Index).size(Size::Small)
                )
        })
    })
}
