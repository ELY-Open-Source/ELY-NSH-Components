//! 0650 DeliveryTimeline: every scan of a parcel as a timeline, newest marked now; a scan opens to show where it happened. (compose bb3b4726)

use ely_nsh_base::{TimelineVariant, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeliveryTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeliveryTimelineProps {
    /// The scans, oldest first.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each scan happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Where each scan happened.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// A rail or ledger.
    #[prop(default)]
    pub variant: Prop<DeliveryTimelineVariant>,
}

/// The looks of [`DeliveryTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeliveryTimelineVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`DeliveryTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeliveryTimelineEvent {
    /// A scan was opened.
    #[args(index)]
    Select(u32),
}

/// every scan of a parcel as a timeline, newest marked now; a scan opens to show where it happened.
#[component]
pub fn DeliveryTimeline(props: DeliveryTimelineProps, cx: Scope<DeliveryTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            timeline().label(copy::DT_LABEL()).events(props.events).times(props.times).details(props.places).now(copy::DT_NOW())
                .current(Prop::bind(move || props.events.with(|e| e.len().saturating_sub(1) as u32)))
                .variant(Prop::bind(move || match props.variant.get() { DeliveryTimelineVariant::Rail => TimelineVariant::Rail, DeliveryTimelineVariant::Ledger => TimelineVariant::Ledger }))
                .on_select(move |i: &u32| cx.emit(DeliveryTimelineEvent::Select(*i)))
        })
    })
}
