//! 1636 RouteOverview: the route before setting off: time, distance and arrival in a strip, the roads it takes in order, and a key to start. (compose eaaaed5c)

use ely_nsh_base::{ButtonVariant, KpiStripVariant, StackVariant, TimelineVariant, button, kpi_strip, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RouteOverview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RouteOverviewProps {
    /// The time, distance and arrival, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// The roads, in order.
    #[prop(default)]
    pub roads: Prop<Vec<SharedString>>,
    /// The length on each road.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// A rail or ledger list of roads.
    #[prop(default)]
    pub variant: Prop<RouteOverviewVariant>,
}

/// The looks of [`RouteOverview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RouteOverviewVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`RouteOverview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RouteOverviewEvent {
    /// Start was pressed.
    Start,
}

/// the route before setting off: time, distance and arrival in a strip, the roads it takes in order, and a key to start.
#[component]
pub fn RouteOverview(props: RouteOverviewProps, cx: Scope<RouteOverviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::RO_LABEL()).items(split(copy::RO_ITEMS())).values(props.figures).variant(KpiStripVariant::Ink)
                )
                .child(
                    timeline().label(copy::RO_ROADS()).events(props.roads).times(props.lengths).now(copy::RO_FIRST())
                        .variant(Prop::bind(move || match props.variant.get() { RouteOverviewVariant::Rail => TimelineVariant::Rail, RouteOverviewVariant::Ledger => TimelineVariant::Ledger }))
                )
                .child(
                    button().label(copy::RO_START()).variant(ButtonVariant::Primary).on_press(move || cx.emit(RouteOverviewEvent::Start))
                )
        })
    })
}
