//! 1079 CohortTable: retention by cohort: the share of each signup cohort still active period by period as shaded cells, measured by users or revenue, with the average after the first period. (compose ffc44666)

use ely_nsh_base::{HeatmapVariant, Size, StackVariant, heatmap, kpi_strip, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CohortTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CohortTableProps {
    /// The signup cohorts.
    #[prop(default)]
    pub cohorts: Prop<Vec<SharedString>>,
    /// The periods after signup.
    #[prop(default)]
    pub periods: Prop<Vec<SharedString>>,
    /// Each cohort's share of users still active per period.
    #[prop(default)]
    pub users: Prop<Vec<Vec<f64>>>,
    /// Each cohort's share of revenue kept per period.
    #[prop(default)]
    pub revenue: Prop<Vec<Vec<f64>>>,
    /// Filled cells or dots.
    #[prop(default)]
    pub variant: Prop<CohortTableVariant>,
}

/// The looks of [`CohortTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CohortTableVariant {
    /// Filled cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`CohortTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CohortTableEvent {
    /// Users (0) or revenue (1) was chosen.
    #[args(metric)]
    Metric(u32),
    /// A cohort was chosen.
    #[args(cohort)]
    Select(u32),
}

/// retention by cohort: the share of each signup cohort still active period by period as shaded cells, measured by users or revenue, with the average after the first period.
#[component]
pub fn CohortTable(props: CohortTableProps, cx: Scope<CohortTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let metric = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let grid = move || if metric.get() == 0 { props.users.get() } else { props.revenue.get() };
            let mean = move || { let g = grid(); let v = g.iter().filter_map(|r| r.get(1).copied()).collect::<Vec<_>>(); if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 } };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::CT_METRIC()).items(split(copy::CT_METRICS())).value(Prop::bind(move || metric.get())).size(Size::Small).on_change(move |i: &u32| { metric.set(*i); cx.emit(CohortTableEvent::Metric(*i)) })
                        )
                        .child(
                            kpi_strip().label(copy::CT_SUMMARY()).items(split(copy::CT_ITEMS())).values(Prop::bind(move || vec![SharedString::from(props.cohorts.with(|c| c.len()).to_string()), SharedString::from(format!("{:.1}%", mean()))]))
                        )
                )
                .child(
                    heatmap().label(copy::CT_LABEL()).rows(props.cohorts).columns(props.periods).values(Prop::bind(grid)).legend(split(copy::CT_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { CohortTableVariant::Cells => HeatmapVariant::Cells, CohortTableVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(CohortTableEvent::Select(*i)))
                )
        })
    })
}
