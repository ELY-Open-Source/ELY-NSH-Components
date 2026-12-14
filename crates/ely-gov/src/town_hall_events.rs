//! 2525 TownHallEvents: town hall meetings: the meetings on a timeline with date and place, and a key to say you are going to the chosen one. (compose 13cd6e1b)

use ely_nsh_base::{StackVariant, TimelineVariant, ToggleButtonVariant, stack, timeline, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TownHallEvents`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TownHallEventsProps {
    /// The meetings.
    #[prop(default)]
    pub meetings: Prop<Vec<SharedString>>,
    /// Each meeting's date and time.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Each meeting's place and topic.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// The meetings you are going to.
    #[prop(default)]
    pub going: Prop<Vec<u32>>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<TownHallEventsVariant>,
}

/// The looks of [`TownHallEvents`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TownHallEventsVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`TownHallEvents`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TownHallEventsEvent {
    /// Going was switched.
    #[args(meeting, going)]
    Going(u32, bool),
}

/// town hall meetings: the meetings on a timeline with date and place, and a key to say you are going to the chosen one.
#[component]
pub fn TownHallEvents(props: TownHallEventsProps, cx: Scope<TownHallEventsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    timeline().label(copy::TH_MEETINGS()).events(props.meetings).times(props.dates).details(props.places).now(copy::TH_NOW()).current(Prop::bind(move || at.get()))
                        .variant(Prop::bind(move || match props.variant.get() { TownHallEventsVariant::Rail => TimelineVariant::Rail, TownHallEventsVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    toggle_button().label(copy::TH_GOING()).pressed(Prop::bind(move || props.going.with(|g| g.contains(&at.get())))).variant(ToggleButtonVariant::Accent)
                        .on_change(move |b: &bool| cx.emit(TownHallEventsEvent::Going(at.get(), *b)))
                )
        })
    })
}
