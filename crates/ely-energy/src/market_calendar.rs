//! 2369 MarketCalendar: the market calendar: auctions, gate closures and settlement runs laid out over the week, each to open. (compose df1b3680)

use ely_nsh_base::{HeadingVariant, StackVariant, WeekViewVariant, heading, stack, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarketCalendar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarketCalendarProps {
    /// The first day shown.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Each event: day from the start, from, to, title and detail.
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// A week or a day.
    #[prop(default)]
    pub variant: Prop<MarketCalendarVariant>,
}

/// The looks of [`MarketCalendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarketCalendarVariant {
    /// A week.
    #[default]
    Week,
    /// A day.
    Day,
}

/// What a [`MarketCalendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarketCalendarEvent {
    /// An event was opened.
    #[args(event)]
    Open(u32),
}

/// the market calendar: auctions, gate closures and settlement runs laid out over the week, each to open.
#[component]
pub fn MarketCalendar(props: MarketCalendarProps, cx: Scope<MarketCalendarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::MC_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    week_view().label(copy::MC_WEEK()).start(props.start).events(props.events).weekdays(split(copy::MC_WEEKDAYS())).now(copy::MC_NOW())
                        .variant(Prop::bind(move || match props.variant.get() { MarketCalendarVariant::Week => WeekViewVariant::Week, MarketCalendarVariant::Day => WeekViewVariant::Day }))
                        .on_select(move |i: &u32| cx.emit(MarketCalendarEvent::Open(*i)))
                )
        })
    })
}
