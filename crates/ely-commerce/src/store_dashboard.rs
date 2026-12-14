//! 0684 StoreDashboard: the shop at a glance: today's readings as a strip, sales over the week as a trace, and what needs seeing to as notices that open. (compose bb3b4726)

use ely_nsh_base::{HeadingVariant, KpiStripVariant, LineChartVariant, ListVariant, StackVariant, heading, kpi_strip, line_chart, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StoreDashboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StoreDashboardProps {
    /// Today's revenue, orders, visitors and conversion.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Sales each day of the week, oldest first.
    #[prop(default)]
    pub sales: Prop<Vec<f64>>,
    /// The days' names.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// What needs seeing to.
    #[prop(default)]
    pub alerts: Prop<Vec<SharedString>>,
    /// A plain or ink strip.
    #[prop(default)]
    pub variant: Prop<StoreDashboardVariant>,
}

/// The looks of [`StoreDashboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StoreDashboardVariant {
    /// A plain strip.
    #[default]
    Strip,
    /// An ink strip.
    Ink,
}

/// What a [`StoreDashboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StoreDashboardEvent {
    /// A notice was opened.
    #[args(index)]
    Open(u32),
}

/// the shop at a glance: today's readings as a strip, sales over the week as a trace, and what needs seeing to as notices that open.
#[component]
pub fn StoreDashboard(props: StoreDashboardProps, cx: Scope<StoreDashboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::DB_TITLE()).variant(HeadingVariant::Title)
                )
                .child(
                    kpi_strip().label(copy::DB_TODAY()).items(split(copy::DB_READINGS())).values(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { StoreDashboardVariant::Strip => KpiStripVariant::Strip, StoreDashboardVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    line_chart().label(copy::DB_SALES()).series(split(copy::DB_SERIES())).values(Prop::bind(move || vec![props.sales.get()])).ticks(props.days).unit(copy::DB_UNIT()).variant(LineChartVariant::Area)
                )
                .child(
                    list().label(copy::DB_ALERTS()).items(props.alerts).empty(copy::DB_CLEAR()).variant(ListVariant::Rows).on_select(move |i: &u32| cx.emit(StoreDashboardEvent::Open(*i)))
                )
        })
    })
}
