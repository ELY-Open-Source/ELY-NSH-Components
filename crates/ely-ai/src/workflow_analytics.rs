//! 2621 WorkflowAnalytics: how a workflow is doing: runs, success rate, p95 time and cost, runs each day, and failures by node. (compose 56501100)

use ely_nsh_base::{BarChartVariant, KpiStripVariant, LineChartVariant, StackVariant, bar_chart, kpi_strip, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkflowAnalytics`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkflowAnalyticsProps {
    /// Runs, success rate, p95 time and cost.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Runs each day.
    #[prop(default)]
    pub runs: Prop<Vec<f64>>,
    /// The nodes that failed.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// Failures at each node.
    #[prop(default)]
    pub failures: Prop<Vec<f64>>,
    /// A line or an area.
    #[prop(default)]
    pub variant: Prop<WorkflowAnalyticsVariant>,
}

/// The looks of [`WorkflowAnalytics`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkflowAnalyticsVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// how a workflow is doing: runs, success rate, p95 time and cost, runs each day, and failures by node.
#[component]
pub fn WorkflowAnalytics(props: WorkflowAnalyticsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::WA_TITLE()).items(split(copy::WA_TERMS())).values(props.figures).variant(KpiStripVariant::Ink)
                )
                .child(
                    line_chart().label(copy::WA_RUNS()).series(split(copy::WA_RUN_SERIES())).ticks(props.days).unit(copy::WA_RUN_UNIT()).values(Prop::bind(move || vec![props.runs.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { WorkflowAnalyticsVariant::Line => LineChartVariant::Line, WorkflowAnalyticsVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    bar_chart().label(copy::WA_FAILS()).series(split(copy::WA_FAIL_SERIES())).categories(props.nodes).values(Prop::bind(move || vec![props.failures.get()])).unit(copy::WA_FAIL_UNIT()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
