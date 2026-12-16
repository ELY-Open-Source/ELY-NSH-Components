//! 2436 EventStream: the live stream of city events: a lamp while the feed is live, and each event with its source, kind and time, filtered by kind. (compose 5fb7f096)

use ely_nsh_base::{ActivityLogVariant, LedIndicatorVariant, Size, StackVariant, activity_log, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EventStream`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EventStreamProps {
    /// Who reported each event.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// What happened.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// Each event's kind, one of the filter words after the first.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each event's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The feed is live.
    #[prop(default)]
    pub live: Prop<bool>,
    /// A ledger or lines.
    #[prop(default)]
    pub variant: Prop<EventStreamVariant>,
}

/// The looks of [`EventStream`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EventStreamVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Lines.
    Lines,
}

/// What a [`EventStream`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EventStreamEvent {
    /// A kind filter was chosen.
    #[args(kind)]
    Filter(u32),
    /// Earlier events were asked for.
    Earlier,
}

/// the live stream of city events: a lamp while the feed is live, and each event with its source, kind and time, filtered by kind.
#[component]
pub fn EventStream(props: EventStreamProps, cx: Scope<EventStreamEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::ES_FEED()).lit(props.live).on(copy::ES_LIVE()).off(copy::ES_HELD()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                )
                .child(
                    activity_log().label(copy::ES_LOG()).actors(props.sources).actions(props.events).kinds(props.kinds).times(props.times).labels(split(copy::ES_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { EventStreamVariant::Ledger => ActivityLogVariant::Ledger, EventStreamVariant::Lines => ActivityLogVariant::Lines }))
                        .on_filter(move |i: &u32| cx.emit(EventStreamEvent::Filter(*i)))
                        .on_earlier(move || cx.emit(EventStreamEvent::Earlier))
                )
        })
    })
}
