//! 2477 TransitFleet: the bus fleet: on time, late and out of service as tabs with their counts, and the buses in the chosen state with route and delay. (compose 13cd6e1b)

use ely_nsh_base::{CardVariant, ListVariant, SegmentedNavVariant, StackVariant, card, list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransitFleet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransitFleetProps {
    /// The buses.
    #[prop(default)]
    pub buses: Prop<Vec<SharedString>>,
    /// Each bus's route.
    #[prop(default)]
    pub routes: Prop<Vec<SharedString>>,
    /// Each bus: 0 on time, 1 late, 2 out of service.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each bus's delay.
    #[prop(default)]
    pub delays: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<TransitFleetVariant>,
}

/// The looks of [`TransitFleet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransitFleetVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`TransitFleet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransitFleetEvent {
    /// A bus was chosen.
    #[args(bus)]
    Select(u32),
}

/// the bus fleet: on time, late and out of service as tabs with their counts, and the buses in the chosen state with route and delay.
#[component]
pub fn TransitFleet(props: TransitFleetProps, cx: Scope<TransitFleetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tab = signal(0u32);
            let shown = move || props.states.with(|s| s.iter().enumerate().filter(|(_, x)| **x == tab.get()).map(|(i, _)| i).collect::<Vec<_>>());
            let counts = move || (0..3u32).map(|k| SharedString::from(props.states.with(|s| s.iter().filter(|x| **x == k).count()).to_string())).collect::<Vec<_>>();
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let lines = move || shown().into_iter().map(|i| SharedString::from(copy::TR_LINE().replace("{route}", &props.routes.with(|r| cell(r, i))).replace("{delay}", &props.delays.with(|d| cell(d, i))))).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::TR_STATES()).items(split(copy::TR_TABS())).counts(Prop::bind(counts)).current(Prop::bind(move || tab.get())).variant(SegmentedNavVariant::Strip)
                        .on_change(move |i: &u32| tab.set(*i))
                )
                .child(
                    card().title(copy::TR_BUSES()).variant(CardVariant::Outline)
                        .child(
                            list().label(copy::TR_BUSES()).items(Prop::bind(move || shown().into_iter().map(|i| props.buses.with(|b| cell(b, i))).collect::<Vec<_>>())).descriptions(Prop::bind(lines)).empty(copy::TR_NONE())
                                .variant(Prop::bind(move || match props.variant.get() { TransitFleetVariant::Rows => ListVariant::Rows, TransitFleetVariant::Index => ListVariant::Index }))
                                .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(TransitFleetEvent::Select(*n as u32)) })
                        )
                )
        })
    })
}
