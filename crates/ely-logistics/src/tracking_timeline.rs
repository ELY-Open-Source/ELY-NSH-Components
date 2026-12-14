//! 0706 TrackingTimeline: every scan of a parcel on a rail, newest last, each with its place; a chip narrows it to the exceptions. (compose ad5a89da)

use ely_nsh_base::{StackVariant, TimelineVariant, stack, timeline, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrackingTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrackingTimelineProps {
    /// Each scan, oldest first.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Where each happened.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// The scans that were exceptions.
    #[prop(default)]
    pub exceptions: Prop<Vec<u32>>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<TrackingTimelineVariant>,
}

/// The looks of [`TrackingTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrackingTimelineVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`TrackingTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrackingTimelineEvent {
    /// A scan was picked.
    #[args(index)]
    Select(u32),
}

/// every scan of a parcel on a rail, newest last, each with its place; a chip narrows it to the exceptions.
#[component]
pub fn TrackingTimeline(props: TrackingTimelineProps, cx: Scope<TrackingTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let only = signal(false);
            let shown = move || props.exceptions.with(|x| (0..props.events.with(|e| e.len())).filter(|i| !only.get() || x.contains(&(*i as u32))).collect::<Vec<_>>());
            let pick = move |all: Vec<SharedString>| shown().into_iter().map(|i| all.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    toggle_chip().label(copy::TL_EXCEPTIONS()).pressed(Prop::bind(move || only.get())).on_change(move |v: &bool| only.set(*v))
                )
                .child(
                    timeline().label(copy::TL_LABEL()).events(Prop::bind(move || pick(props.events.get()))).times(Prop::bind(move || pick(props.times.get()))).details(Prop::bind(move || pick(props.places.get()))).now(copy::TL_NOW())
                        .current(Prop::bind(move || shown().len().saturating_sub(1) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { TrackingTimelineVariant::Rail => TimelineVariant::Rail, TrackingTimelineVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(TrackingTimelineEvent::Select(at as u32)) })
                )
        })
    })
}
