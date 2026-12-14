//! 2419 AppointmentGov: booking a visit: the office, a day on the calendar, a time slot, and a key to book once an office is picked. (compose 13cd6e1b)

use ely_nsh_base::{ButtonVariant, CalendarVariant, SelectItem, Size, StackVariant, button, calendar, segmented_control, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AppointmentGov`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AppointmentGovProps {
    /// The offices.
    #[prop(default)]
    pub offices: Prop<Vec<SharedString>>,
    /// The free times on the day.
    #[prop(default)]
    pub slots: Prop<Vec<SharedString>>,
    /// The first day shown, `2026-12-09`.
    #[prop(default)]
    pub day: Prop<SharedString>,
    /// A ruled or plain calendar.
    #[prop(default)]
    pub variant: Prop<AppointmentGovVariant>,
}

/// The looks of [`AppointmentGov`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AppointmentGovVariant {
    /// A ruled calendar.
    #[default]
    Ruled,
    /// A plain calendar.
    Plain,
}

/// What a [`AppointmentGov`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppointmentGovEvent {
    /// A visit was booked.
    #[args(office, day, slot)]
    Book(u32, String, u32),
}

/// booking a visit: the office, a day on the calendar, a time slot, and a key to book once an office is picked.
#[component]
pub fn AppointmentGov(props: AppointmentGovProps, cx: Scope<AppointmentGovEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let office = signal(Option::<SharedString>::None);
            let day = signal(props.day.get_untracked());
            effect(move || day.set(props.day.get()));
            let slot = signal(0u32);
            let items = move || props.offices.with(|o| o.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let at = move || office.with(|o| o.as_ref().and_then(|v| v.parse::<u32>().ok()));
            stack().variant(StackVariant::Column)
                .child(
                    select().label(copy::AP_OFFICE()).items(Prop::bind(items)).value(Prop::bind(move || office.get())).placeholder(copy::AP_PICK()).on_change(move |v: &String| office.set(Some(SharedString::from(v.clone()))))
                )
                .child(
                    calendar().label(copy::AP_DAY()).value(Prop::bind(move || day.get())).controls(split(copy::AP_MONTH_KEYS())).weekdays(split(copy::AP_WEEKDAYS())).months(split(copy::AP_MONTHS()))
                        .variant(Prop::bind(move || match props.variant.get() { AppointmentGovVariant::Ruled => CalendarVariant::Ruled, AppointmentGovVariant::Plain => CalendarVariant::Plain }))
                        .on_change(move |v: &String| day.set(SharedString::from(v.clone())))
                )
                .child(
                    segmented_control().label(copy::AP_TIMES()).items(props.slots).value(Prop::bind(move || slot.get())).size(Size::Small).on_change(move |i: &u32| slot.set(*i))
                )
                .child(
                    button().label(copy::AP_BOOK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at().is_none()))
                        .on_press(move || if let Some(o) = at() { cx.emit(AppointmentGovEvent::Book(o, day.get().to_string(), slot.get())) })
                )
        })
    })
}
