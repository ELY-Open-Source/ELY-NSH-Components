//! 0839 SlotPicker: picking an appointment time: a day on the calendar, that day's open times as rows, the pick read back as day and time, and a key to hold it. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, CalendarVariant, ListVariant, MonoReadoutVariant, StackVariant, button, calendar, list, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SlotPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SlotPickerProps {
    /// The day shown first, `2026-12-09`.
    #[prop(default)]
    pub day: Prop<SharedString>,
    /// The open times that day.
    #[prop(default)]
    pub slots: Prop<Vec<SharedString>>,
    /// Ruled or plain calendar.
    #[prop(default)]
    pub variant: Prop<SlotPickerVariant>,
}

/// The looks of [`SlotPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SlotPickerVariant {
    /// A ruled calendar.
    #[default]
    Ruled,
    /// A plain calendar.
    Plain,
}

/// What a [`SlotPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SlotPickerEvent {
    /// Another day was picked.
    #[args(day)]
    Day(String),
    /// A time was held.
    #[args(day, time)]
    Hold(String, String),
}

/// picking an appointment time: a day on the calendar, that day's open times as rows, the pick read back as day and time, and a key to hold it.
#[component]
pub fn SlotPicker(props: SlotPickerProps, cx: Scope<SlotPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let date = signal(String::new());
            effect(move || date.set(props.day.get().to_string()));
            let time = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    calendar().label(copy::SL_CALENDAR()).value(Prop::bind(move || SharedString::from(date.get()))).controls(split(copy::SL_MONTH_KEYS())).weekdays(split(copy::SL_WEEKDAYS())).months(split(copy::SL_MONTHS()))
                        .variant(Prop::bind(move || match props.variant.get() { SlotPickerVariant::Ruled => CalendarVariant::Ruled, SlotPickerVariant::Plain => CalendarVariant::Plain }))
                        .on_change(move |d: &String| { date.set(d.clone()); time.set(String::new()); cx.emit(SlotPickerEvent::Day(d.clone())) })
                )
                .child(
                    list().label(copy::SL_TIMES()).items(props.slots).empty(copy::SL_NONE()).variant(ListVariant::Index)
                        .on_select(move |i: &u32| time.set(props.slots.with(|s| s.get(*i as usize).map(|x| x.to_string()).unwrap_or_default())))
                )
                .child(
                    mono_readout().label(copy::SL_PICKED()).value(Prop::bind(move || SharedString::from(format!("{} {}", date.get(), time.get())))).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    button().label(copy::SL_HOLD()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || time.with(|t| t.is_empty()))).on_press(move || cx.emit(SlotPickerEvent::Hold(date.get(), time.get())))
                )
        })
    })
}
