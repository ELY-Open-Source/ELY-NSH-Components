//! 1646 ChargerOnRoute: the chargers along the route on a rail, each with when the car reaches it and its power and free bays. (compose eaaaed5c)

use ely_nsh_base::{PanelVariant, TimelineVariant, panel, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargerOnRoute`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargerOnRouteProps {
    /// The chargers, in route order.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When the car reaches each.
    #[prop(default)]
    pub reach: Prop<Vec<SharedString>>,
    /// Each charger's power and free bays.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The next charger.
    #[prop(default)]
    pub next: Prop<u32>,
    /// A rail or ledger.
    #[prop(default)]
    pub variant: Prop<ChargerOnRouteVariant>,
}

/// The looks of [`ChargerOnRoute`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargerOnRouteVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`ChargerOnRoute`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargerOnRouteEvent {
    /// A charger was picked.
    #[args(charger)]
    Pick(u32),
}

/// the chargers along the route on a rail, each with when the car reaches it and its power and free bays.
#[component]
pub fn ChargerOnRoute(props: ChargerOnRouteProps, cx: Scope<ChargerOnRouteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::CO_TITLE()).meta(Prop::bind(move || SharedString::from(copy::CO_COUNT().replace("{n}", &props.names.with(|n| n.len()).to_string())))).variant(PanelVariant::Ruled)
                .child(
                    timeline().label(copy::CO_TITLE()).events(props.names).times(props.reach).details(props.details).now(copy::CO_NEXT()).current(props.next)
                        .variant(Prop::bind(move || match props.variant.get() { ChargerOnRouteVariant::Rail => TimelineVariant::Rail, ChargerOnRouteVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ChargerOnRouteEvent::Pick(*i)))
                )
        })
    })
}
