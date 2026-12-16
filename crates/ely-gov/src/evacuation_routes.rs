//! 2455 EvacuationRoutes: choosing an evacuation route: each route with its walk time and whether it is open, and the chosen route's turns in order. (compose 5fb7f096)

use ely_nsh_base::{ListVariant, RadioGroupVariant, Size, StackVariant, list, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EvacuationRoutes`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EvacuationRoutesProps {
    /// The routes.
    #[prop(default)]
    pub routes: Prop<Vec<SharedString>>,
    /// Each route's walk time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each route: 0 open, 1 busy, 2 closed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each route's turns, in order.
    #[prop(default)]
    pub turns: Prop<Vec<Vec<SharedString>>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<EvacuationRoutesVariant>,
}

/// The looks of [`EvacuationRoutes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EvacuationRoutesVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`EvacuationRoutes`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EvacuationRoutesEvent {
    /// A route was chosen.
    #[args(route)]
    Choose(u32),
}

/// choosing an evacuation route: each route with its walk time and whether it is open, and the chosen route's turns in order.
#[component]
pub fn EvacuationRoutes(props: EvacuationRoutesProps, cx: Scope<EvacuationRoutesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::ER_ROUTES()).items(props.routes).hints(props.times).meta(Prop::bind(move || props.states.with(|s| s.iter().map(|x| nth(copy::ER_STATES(), *x)).collect::<Vec<_>>()))).value(Prop::bind(move || at.get()))
                        .variant(Prop::bind(move || match props.variant.get() { EvacuationRoutesVariant::List => RadioGroupVariant::List, EvacuationRoutesVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(EvacuationRoutesEvent::Choose(*i)) })
                )
                .child(
                    list().label(copy::ER_TURNS()).items(Prop::bind(move || props.turns.with(|t| t.get(at.get() as usize).cloned().unwrap_or_default()))).empty(copy::ER_NO_TURNS()).variant(ListVariant::Index).size(Size::Small)
                )
        })
    })
}
