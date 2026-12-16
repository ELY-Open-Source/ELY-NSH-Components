//! 1019 EventCalendar: what is on at school: the month with a day to pick, chips for the kinds of event, and the events from that day on as an agenda. (compose 06b0671c)

use ely_nsh_base::{AgendaViewVariant, CalendarVariant, ChipSelectVariant, Size, StackVariant, agenda_view, calendar, chip_select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EventCalendar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EventCalendarProps {
    /// Each event: date, from, to, title, place.
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// Each event's kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Ruled or compact agenda.
    #[prop(default)]
    pub variant: Prop<EventCalendarVariant>,
}

/// The looks of [`EventCalendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EventCalendarVariant {
    /// Ruled.
    #[default]
    Ruled,
    /// Compact.
    Compact,
}

/// What a [`EventCalendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EventCalendarEvent {
    /// A day was picked.
    #[args(day)]
    Day(String),
    /// An event was opened, by index in the full list.
    #[args(event)]
    Open(u32),
}

/// what is on at school: the month with a day to pick, chips for the kinds of event, and the events from that day on as an agenda.
#[component]
pub fn EventCalendar(props: EventCalendarProps, cx: Scope<EventCalendarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let day = signal(String::new());
            let picked = signal(Vec::<String>::new());
            let kinds = move || { let mut k: Vec<SharedString> = Vec::new(); for x in props.kinds.get() { if !k.contains(&x) { k.push(x) } } k };
            let keep = move || props.events.with(|e| props.kinds.with(|k| (0..e.len()).filter(|i| day.with(|d| d.is_empty() || e[*i].first().is_some_and(|x| x.as_ref() >= d.as_str()))
                && picked.with(|p| p.is_empty() || k.get(*i).is_some_and(|x| p.iter().any(|y| y.as_str() == x.as_ref())))).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    calendar().label(copy::EC_MONTH()).controls(split(copy::EC_CONTROLS())).weekdays(split(copy::EC_WEEKDAYS())).months(split(copy::EC_MONTHS())).variant(CalendarVariant::Plain)
                        .on_change(move |v: &String| { day.set(v.clone()); cx.emit(EventCalendarEvent::Day(v.clone())) })
                )
                .child(
                    chip_select().label(copy::EC_KINDS()).items(Prop::bind(kinds)).variant(ChipSelectVariant::Accent).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    agenda_view().label(copy::EC_LABEL()).weekdays(split(copy::EC_WEEKDAYS())).months(split(copy::EC_MONTHS())).today(copy::EC_TODAY()).empty(copy::EC_EMPTY())
                        .events(Prop::bind(move || { let k = keep(); props.events.with(|e| k.iter().map(|i| e[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { EventCalendarVariant::Ruled => AgendaViewVariant::Ruled, EventCalendarVariant::Compact => AgendaViewVariant::Compact }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { cx.emit(EventCalendarEvent::Open(*x as u32)) } })
                )
        })
    })
}
