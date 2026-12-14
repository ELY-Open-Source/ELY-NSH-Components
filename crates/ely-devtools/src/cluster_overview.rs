//! 1238 ClusterOverview: a Kubernetes cluster at a glance: its version, node and pod counts, cluster CPU and memory on two gauges, and a grid of every node's CPU, memory and pod load. (compose 849b3d11)

use ely_nsh_base::{GaugeChartVariant, HeatmapVariant, KpiStripVariant, Size, StackVariant, gauge_chart, heatmap, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClusterOverview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClusterOverviewProps {
    /// The Kubernetes version.
    #[prop(default)]
    pub version: Prop<SharedString>,
    /// The nodes.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// Each node's CPU use in percent.
    #[prop(default)]
    pub cpu: Prop<Vec<f64>>,
    /// Each node's memory use in percent.
    #[prop(default)]
    pub memory: Prop<Vec<f64>>,
    /// Each node's pods, in percent of its pod limit.
    #[prop(default)]
    pub pods: Prop<Vec<f64>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<ClusterOverviewVariant>,
}

/// The looks of [`ClusterOverview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClusterOverviewVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`ClusterOverview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClusterOverviewEvent {
    /// A node was picked.
    #[args(node)]
    Node(u32),
}

/// a Kubernetes cluster at a glance: its version, node and pod counts, cluster CPU and memory on two gauges, and a grid of every node's CPU, memory and pod load.
#[component]
pub fn ClusterOverview(props: ClusterOverviewProps, cx: Scope<ClusterOverviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mean = |v: &Vec<f64>| if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 };
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::CL_STATS()).items(split(copy::CL_STAT_NAMES())).variant(KpiStripVariant::Ink)
                        .values(Prop::bind(move || vec![props.version.get(), SharedString::from(props.nodes.with(|n| n.len()).to_string())]))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::CL_CPU()).value(Prop::bind(move || props.cpu.with(mean))).max(100.0).unit("%").marks(split(copy::CL_MARKS())).variant(GaugeChartVariant::Arc).size(Size::Small)
                        )
                        .child(
                            gauge_chart().label(copy::CL_MEMORY()).value(Prop::bind(move || props.memory.with(mean))).max(100.0).unit("%").marks(split(copy::CL_MARKS())).variant(GaugeChartVariant::Arc).size(Size::Small)
                        )
                )
                .child(
                    heatmap().label(copy::CL_GRID()).rows(props.nodes).columns(split(copy::CL_COLUMNS())).legend(split(copy::CL_LEGEND()))
                        .values(Prop::bind(move || props.nodes.with(|n| props.cpu.with(|c| props.memory.with(|m| props.pods.with(|p| (0..n.len()).map(|i| vec![c.get(i).copied().unwrap_or(0.0), m.get(i).copied().unwrap_or(0.0), p.get(i).copied().unwrap_or(0.0)]).collect::<Vec<_>>()))))))
                        .variant(Prop::bind(move || match props.variant.get() { ClusterOverviewVariant::Cells => HeatmapVariant::Cells, ClusterOverviewVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(ClusterOverviewEvent::Node(i / 3)))
                )
        })
    })
}
