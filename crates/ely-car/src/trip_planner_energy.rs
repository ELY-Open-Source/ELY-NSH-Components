//! 1705 TripPlannerEnergy: a long trip's energy: the charge on arrival, the charging stops and the total time in a strip, then each leg with the charge it ends on. (compose eaaaed5c)

use ely_nsh_base::{KpiStripVariant, ListVariant, StackVariant, kpi_strip, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TripPlannerEnergy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TripPlannerEnergyProps {
    /// Arrival charge, charging stops, total time, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Each leg.
    #[prop(default)]
    pub legs: Prop<Vec<SharedString>>,
    /// The charge each leg ends on.
    #[prop(default)]
    pub ends: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<TripPlannerEnergyVariant>,
}

/// The looks of [`TripPlannerEnergy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TripPlannerEnergyVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`TripPlannerEnergy`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TripPlannerEnergyEvent {
    /// A leg was picked.
    #[args(leg)]
    Pick(u32),
}

/// a long trip's energy: the charge on arrival, the charging stops and the total time in a strip, then each leg with the charge it ends on.
#[component]
pub fn TripPlannerEnergy(props: TripPlannerEnergyProps, cx: Scope<TripPlannerEnergyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::TE_LABEL()).items(split(copy::TE_ITEMS())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    list().label(copy::TE_LEGS()).items(props.legs).descriptions(props.ends).empty(copy::TE_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { TripPlannerEnergyVariant::Rows => ListVariant::Rows, TripPlannerEnergyVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(TripPlannerEnergyEvent::Pick(*i)))
                )
        })
    })
}
