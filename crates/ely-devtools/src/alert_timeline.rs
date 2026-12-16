//! 1207 AlertTimeline: when alerts fire: totals for the period, each alert's firings per hour as a heat grid, and the latest firings on a ledger. (compose 82517136)

use ely_nsh_base::{HeatmapVariant, KpiStripVariant, StackVariant, TimelineVariant, heatmap, kpi_strip, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlertTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlertTimelineProps {
    /// The alert rules.
    #[prop(default)]
    pub alerts: Prop<Vec<SharedString>>,
    /// The hour names.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Each alert's firings per hour.
    #[prop(default)]
    pub counts: Prop<Vec<Vec<f64>>>,
    /// The latest firings, oldest first.
    #[prop(default)]
    pub firings: Prop<Vec<SharedString>>,
    /// When each fired.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<AlertTimelineVariant>,
}

/// The looks of [`AlertTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlertTimelineVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`AlertTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertTimelineEvent {
    /// An alert's row was picked.
    #[args(alert)]
    Alert(u32),
    /// A firing was opened.
    #[args(firing)]
    Firing(u32),
}

/// when alerts fire: totals for the period, each alert's firings per hour as a heat grid, and the latest firings on a ledger.
#[component]
pub fn AlertTimeline(props: AlertTimelineProps, cx: Scope<AlertTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let busiest = move || props.counts.with(|c| props.hours.with(|h| (0..h.len()).max_by(|a, b| c.iter().map(|r| r.get(*a).copied().unwrap_or(0.0)).sum::<f64>().total_cmp(&c.iter().map(|r| r.get(*b).copied().unwrap_or(0.0)).sum::<f64>())).and_then(|i| h.get(i).cloned()).unwrap_or_default()));
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::AT_STATS()).items(split(copy::AT_STAT_NAMES())).variant(KpiStripVariant::Ink)
                        .values(Prop::bind(move || vec![SharedString::from(props.alerts.with(|a| a.len()).to_string()), SharedString::from(format!("{:.0}", props.counts.with(|c| c.iter().flatten().sum::<f64>()))), busiest()]))
                )
                .child(
                    heatmap().label(copy::AT_LABEL()).rows(props.alerts).columns(props.hours).values(props.counts).legend(split(copy::AT_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { AlertTimelineVariant::Cells => HeatmapVariant::Cells, AlertTimelineVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(AlertTimelineEvent::Alert(*i / props.hours.with(|h| h.len().max(1)) as u32)))
                )
                .child(
                    timeline().label(copy::AT_RECENT()).events(props.firings).times(props.times).details(Vec::<SharedString>::new()).now(copy::AT_NOW()).variant(TimelineVariant::Ledger)
                        .current(Prop::bind(move || props.firings.with(|f| f.len().saturating_sub(1)) as u32))
                        .on_select(move |i: &u32| cx.emit(AlertTimelineEvent::Firing(*i)))
                )
        })
    })
}
