//! 2412 HseDashboard: health, safety and environment: the injury rates, days since a lost-time injury, incidents by type, and the open actions, each to open. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, CounterVariant, KpiStripVariant, ListVariant, Size, StackVariant, bar_chart, counter, kpi_strip, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HseDashboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HseDashboardProps {
    /// The recordable rate, lost-time rate and near misses.
    #[prop(default)]
    pub rates: Prop<Vec<SharedString>>,
    /// Days since the last lost-time injury.
    #[prop(default)]
    pub days: Prop<u32>,
    /// The incident types.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Incidents of each type this year.
    #[prop(default)]
    pub incidents: Prop<Vec<f64>>,
    /// The open actions.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Cells or ink.
    #[prop(default)]
    pub variant: Prop<HseDashboardVariant>,
}

/// The looks of [`HseDashboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HseDashboardVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink.
    Ink,
}

/// What a [`HseDashboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HseDashboardEvent {
    /// An action was opened.
    #[args(action)]
    Open(u32),
}

/// health, safety and environment: the injury rates, days since a lost-time injury, incidents by type, and the open actions, each to open.
#[component]
pub fn HseDashboard(props: HseDashboardProps, cx: Scope<HseDashboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            counter().label(copy::HS_DAYS()).value(props.days).places(4)
                                .variant(Prop::bind(move || match props.variant.get() { HseDashboardVariant::Cells => CounterVariant::Cells, HseDashboardVariant::Ink => CounterVariant::Ink }))
                        )
                        .child(
                            kpi_strip().label(copy::HS_RATES()).items(split(copy::HS_ITEMS())).values(props.rates).variant(KpiStripVariant::Strip)
                        )
                )
                .child(
                    bar_chart().label(copy::HS_INCIDENTS()).series(split(copy::HS_SERIES())).values(Prop::bind(move || vec![props.incidents.get()])).categories(props.kinds).unit(copy::HS_UNIT()).variant(BarChartVariant::Grouped)
                )
                .child(
                    list().label(copy::HS_ACTIONS()).items(props.actions).empty(copy::HS_NONE()).variant(ListVariant::Index).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(HseDashboardEvent::Open(*i)))
                )
        })
    })
}
