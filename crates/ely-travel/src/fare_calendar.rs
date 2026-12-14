//! 1788 FareCalendar: when it is cheapest to fly: a month to pick the day on, the fare each day as bars under it, and the lowest fare named. (compose f117ead0)

use ely_nsh_base::{CalendarVariant, SparklineVariant, StackVariant, TextVariant, calendar, sparkline, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FareCalendar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FareCalendarProps {
    /// The day picked, `2026-12-09`.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// The fare each day of the month.
    #[prop(default)]
    pub fares: Prop<Vec<f64>>,
    /// The lowest fare and its day, as shown.
    #[prop(default)]
    pub lowest: Prop<SharedString>,
    /// A ruled or plain month.
    #[prop(default)]
    pub variant: Prop<FareCalendarVariant>,
}

/// The looks of [`FareCalendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FareCalendarVariant {
    /// A ruled month.
    #[default]
    Ruled,
    /// A plain month.
    Plain,
}

/// What a [`FareCalendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FareCalendarEvent {
    /// A day was picked.
    #[args(date)]
    Pick(String),
}

/// when it is cheapest to fly: a month to pick the day on, the fare each day as bars under it, and the lowest fare named.
#[component]
pub fn FareCalendar(props: FareCalendarProps, cx: Scope<FareCalendarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    calendar().label(copy::FL_LABEL()).value(props.date).controls(split(copy::FL_CONTROLS())).weekdays(split(copy::FL_WEEKDAYS())).months(split(copy::FL_MONTHS()))
                        .variant(Prop::bind(move || match props.variant.get() { FareCalendarVariant::Ruled => CalendarVariant::Ruled, FareCalendarVariant::Plain => CalendarVariant::Plain }))
                        .on_change(move |d: &String| cx.emit(FareCalendarEvent::Pick(d.clone())))
                )
                .child(
                    sparkline().label(copy::FL_TREND()).values(props.fares).unit(copy::FL_UNIT()).variant(SparklineVariant::Bars)
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::FL_LOWEST().replace("{fare}", &props.lowest.get())))).variant(TextVariant::Body)
                )
        })
    })
}
