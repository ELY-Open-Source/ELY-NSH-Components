//! 1197 MetricsExplorer: one metric at a time: a picker of metrics, a range switch, the metric's trace over the range, and its low, mean and high. (compose 849b3d11)

use ely_nsh_base::{LineChartVariant, SelectItem, Size, StackVariant, kpi_strip, line_chart, segmented_control, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MetricsExplorer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MetricsExplorerProps {
    /// The metric names.
    #[prop(default)]
    pub metrics: Prop<Vec<SharedString>>,
    /// The time of each sample.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Each metric's samples, one per tick.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Each metric's unit.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<MetricsExplorerVariant>,
}

/// The looks of [`MetricsExplorer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MetricsExplorerVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// What a [`MetricsExplorer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MetricsExplorerEvent {
    /// Another metric was picked.
    #[args(metric)]
    Metric(u32),
}

/// one metric at a time: a picker of metrics, a range switch, the metric's trace over the range, and its low, mean and high.
#[component]
pub fn MetricsExplorer(props: MetricsExplorerProps, cx: Scope<MetricsExplorerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let range = signal(2u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cut = move |n: usize| match range.get() { 0 => n / 4, 1 => n / 2, _ => n }.clamp(1.min(n), n);
            let series = move || props.values.with(|v| v.get(at.get() as usize).map(|s| s[s.len() - cut(s.len())..].to_vec()).unwrap_or_default());
            let unit = move || props.units.with(|u| u.get(at.get() as usize).cloned().unwrap_or_default());
            let name = move || props.metrics.with(|m| m.get(at.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            select().label(copy::ME_METRIC()).placeholder(copy::ME_PICK()).clear("").size(Size::Small)
                                .items(Prop::bind(move || props.metrics.with(|m| m.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>())))
                                .value(Prop::bind(move || Some(SharedString::from(at.get().to_string()))))
                                .on_change(move |v: &String| { if let Ok(i) = v.parse::<u32>() { at.set(i); cx.emit(MetricsExplorerEvent::Metric(i)) } })
                        )
                        .child(
                            segmented_control().label(copy::ME_RANGE()).items(split(copy::ME_RANGES())).value(Prop::bind(move || range.get())).size(Size::Small).on_change(move |i: &u32| range.set(*i))
                        )
                )
                .child(
                    line_chart().label(Prop::bind(name)).series(Prop::bind(move || vec![name()])).values(Prop::bind(move || vec![series()])).unit(Prop::bind(unit))
                        .ticks(Prop::bind(move || props.ticks.with(|t| t[t.len() - cut(t.len())..].to_vec())))
                        .variant(Prop::bind(move || match props.variant.get() { MetricsExplorerVariant::Line => LineChartVariant::Line, MetricsExplorerVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    kpi_strip().label(copy::ME_STATS()).items(split(copy::ME_STAT_NAMES()))
                        .values(Prop::bind(move || { let s = series(); let u = unit(); let n = s.len().max(1) as f64;
                        [s.iter().copied().fold(f64::INFINITY, f64::min), s.iter().sum::<f64>() / n, s.iter().copied().fold(f64::NEG_INFINITY, f64::max)].iter().map(|x| SharedString::from(if x.is_finite() { format!("{x:.1} {u}") } else { "–".to_string() })).collect::<Vec<_>>() }))
                )
        })
    })
}
