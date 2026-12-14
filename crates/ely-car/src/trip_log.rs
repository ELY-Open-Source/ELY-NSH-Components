//! 1721 TripLog: past trips on a ledger, each with when it started and its distance and energy, sorted by date, distance or energy. (compose eaaaed5c)

use ely_nsh_base::{SortMenuEvent, StackVariant, TimelineVariant, sort_menu, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TripLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TripLogProps {
    /// Each trip, from and to.
    #[prop(default)]
    pub trips: Prop<Vec<SharedString>>,
    /// When each started.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each trip's distance and energy.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// A rail or ledger.
    #[prop(default)]
    pub variant: Prop<TripLogVariant>,
}

/// The looks of [`TripLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TripLogVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`TripLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TripLogEvent {
    /// A trip was picked.
    #[args(trip)]
    Pick(u32),
    /// The sort changed.
    #[args(key, ascending)]
    Sort(u32, bool),
}

/// past trips on a ledger, each with when it started and its distance and energy, sorted by date, distance or energy.
#[component]
pub fn TripLog(props: TripLogProps, cx: Scope<TripLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    sort_menu().label(copy::TL_SORT()).keys(split(copy::TL_KEYS())).ascending(copy::TL_UP()).descending(copy::TL_DOWN()).trigger(copy::TL_SORT())
                        .on_change(move |e: &SortMenuEvent| { let SortMenuEvent::Change(k, a) = e; cx.emit(TripLogEvent::Sort(*k, *a)) })
                )
                .child(
                    timeline().label(copy::TL_LABEL()).events(props.trips).times(props.times).details(props.details).now(copy::TL_LATEST()).current(Prop::bind(move || props.trips.with(|t| t.len().saturating_sub(1) as u32)))
                        .variant(Prop::bind(move || match props.variant.get() { TripLogVariant::Rail => TimelineVariant::Rail, TripLogVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(TripLogEvent::Pick(*i)))
                )
        })
    })
}
