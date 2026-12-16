//! 2526 CivicCalendar: the civic calendar: a month to pick a day on, and that day's civic events with their time and place. (compose 5fb7f096)

use ely_nsh_base::{CalendarVariant, StackVariant, calendar, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CivicCalendar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CivicCalendarProps {
    /// Each event: date, time, title, place.
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// The day shown first, `2026-12-09`.
    #[prop(default)]
    pub day: Prop<SharedString>,
    /// A ruled or plain month.
    #[prop(default)]
    pub variant: Prop<CivicCalendarVariant>,
}

/// The looks of [`CivicCalendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CivicCalendarVariant {
    /// A ruled month.
    #[default]
    Ruled,
    /// A plain month.
    Plain,
}

/// What a [`CivicCalendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CivicCalendarEvent {
    /// An event was opened.
    #[args(event)]
    Open(u32),
}

/// the civic calendar: a month to pick a day on, and that day's civic events with their time and place.
#[component]
pub fn CivicCalendar(props: CivicCalendarProps, cx: Scope<CivicCalendarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let day = signal(props.day.get_untracked());
            effect(move || day.set(props.day.get()));
            let cell = |r: &Vec<SharedString>, k: usize| r.get(k).cloned().unwrap_or_default();
            let shown = move || props.events.with(|e| e.iter().enumerate().filter(|(_, r)| cell(r, 0) == day.get()).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Row)
                .child(
                    calendar().label(copy::CV_MONTH()).value(Prop::bind(move || day.get())).controls(split(copy::CV_MONTH_KEYS())).weekdays(split(copy::CV_WEEKDAYS())).months(split(copy::CV_MONTHS()))
                        .variant(Prop::bind(move || match props.variant.get() { CivicCalendarVariant::Ruled => CalendarVariant::Ruled, CivicCalendarVariant::Plain => CalendarVariant::Plain }))
                        .on_change(move |v: &String| day.set(SharedString::from(v.clone())))
                )
                .child(
                    list().label(copy::CV_DAY()).items(Prop::bind(move || shown().into_iter().map(|i| props.events.with(|e| cell(&e[i], 2))).collect::<Vec<_>>()))
                        .descriptions(Prop::bind(move || shown().into_iter().map(|i| props.events.with(|e| SharedString::from(copy::CV_LINE().replace("{time}", &cell(&e[i], 1)).replace("{place}", &cell(&e[i], 3))))).collect::<Vec<_>>())).empty(copy::CV_NONE())
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(CivicCalendarEvent::Open(*n as u32)) })
                )
        })
    })
}
