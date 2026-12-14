//! 1542 EventTimeline: the day's security events on a line, oldest first, under the day and a count of events. (compose 7fde77d6)

use ely_nsh_base::{BadgeVariant, HeadingVariant, Size, StackVariant, TimelineVariant, badge, heading, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EventTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EventTimelineProps {
    /// The day shown.
    #[prop(default)]
    pub day: Prop<SharedString>,
    /// The events.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each event's detail.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// A rail or ledger.
    #[prop(default)]
    pub variant: Prop<EventTimelineVariant>,
}

/// The looks of [`EventTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EventTimelineVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`EventTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EventTimelineEvent {
    /// An event was opened.
    #[args(index)]
    Select(u32),
}

/// the day's security events on a line, oldest first, under the day and a count of events.
#[component]
pub fn EventTimeline(props: EventTimelineProps, cx: Scope<EventTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let count = move || SharedString::from(copy::ET_COUNT().replace("{n}", &props.events.with(|e| e.len()).to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.day).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(count)).announce(Prop::bind(count)).variant(BadgeVariant::Outline).size(Size::Small)
                        )
                )
                .child(
                    timeline().label(copy::ET_LABEL()).events(props.events).times(props.times).details(props.details).now(copy::ET_NOW()).current(Prop::bind(move || props.events.with(|e| e.len().saturating_sub(1)) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { EventTimelineVariant::Rail => TimelineVariant::Rail, EventTimelineVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(EventTimelineEvent::Select(*i)))
                )
        })
    })
}
