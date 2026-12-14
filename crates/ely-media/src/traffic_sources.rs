//! 2024 TrafficSources: where viewers come from: search, suggested, external, browse and direct as a ring with the total views, and a legend that hides a source. (compose 91068e5b)

use ely_nsh_base::{ChartLegendEvent, ChartLegendVariant, PieChartVariant, StackVariant, chart_legend, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrafficSources`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrafficSourcesProps {
    /// The sources.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The views from each.
    #[prop(default)]
    pub views: Prop<Vec<f64>>,
    /// A donut or a pie.
    #[prop(default)]
    pub variant: Prop<TrafficSourcesVariant>,
}

/// The looks of [`TrafficSources`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrafficSourcesVariant {
    /// A donut.
    #[default]
    Donut,
    /// A pie.
    Pie,
}

/// What a [`TrafficSources`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrafficSourcesEvent {
    /// A source was hidden or shown.
    #[args(source, hidden)]
    Hide(u32, bool),
}

/// where viewers come from: search, suggested, external, browse and direct as a ring with the total views, and a legend that hides a source.
#[component]
pub fn TrafficSources(props: TrafficSourcesProps, cx: Scope<TrafficSourcesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let off = signal(Vec::<u32>::new());
            stack().variant(StackVariant::Column)
                .child(
                    pie_chart().label(copy::TR_TITLE()).unit(copy::TR_UNIT())
                        .slices(Prop::bind(move || { let o = off.get(); props.sources.with(|s| s.iter().enumerate().filter(|(i, _)| !o.contains(&(*i as u32))).map(|(_, v)| v.clone()).collect::<Vec<_>>()) }))
                        .values(Prop::bind(move || { let o = off.get(); props.views.with(|s| s.iter().enumerate().filter(|(i, _)| !o.contains(&(*i as u32))).map(|(_, v)| *v).collect::<Vec<_>>()) }))
                        .total(Prop::bind(move || { let o = off.get(); let t: f64 = props.views.with(|s| s.iter().enumerate().filter(|(i, _)| !o.contains(&(*i as u32))).map(|(_, v)| *v).sum()); SharedString::from(copy::TR_TOTAL().replace("{n}", &format!("{t:.0}"))) }))
                        .variant(Prop::bind(move || match props.variant.get() { TrafficSourcesVariant::Donut => PieChartVariant::Donut, TrafficSourcesVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    chart_legend().label(copy::TR_LEGEND()).items(props.sources).hidden(copy::TR_HIDDEN()).variant(ChartLegendVariant::Row)
                        .on_toggle(move |e: &ChartLegendEvent| { let ChartLegendEvent::Toggle(i, h) = e; off.update(|o| { o.retain(|x| x != i); if *h { o.push(*i) } }); cx.emit(TrafficSourcesEvent::Hide(*i, *h)) })
                )
        })
    })
}
