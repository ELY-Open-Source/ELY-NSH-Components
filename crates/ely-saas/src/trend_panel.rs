//! 1068 TrendPanel: a figure over time on a panel: the grain picked by day, week or month, a legend whose keys hide or show each series, and the lines or areas. (compose ffc44666)

use ely_nsh_base::{ChartLegendEvent, LineChartVariant, PanelVariant, Size, chart_legend, line_chart, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrendPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrendPanelProps {
    /// The series names.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// Each series' values.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The points along the bottom.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<TrendPanelVariant>,
}

/// The looks of [`TrendPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrendPanelVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`TrendPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrendPanelEvent {
    /// Another grain was chosen.
    #[args(grain)]
    Grain(u32),
}

/// a figure over time on a panel: the grain picked by day, week or month, a legend whose keys hide or show each series, and the lines or areas.
#[component]
pub fn TrendPanel(props: TrendPanelProps, cx: Scope<TrendPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let grain = signal(0u32);
            let hidden = signal(Vec::<u32>::new());
            let shown = move || props.series.with(|s| (0..s.len() as u32).filter(|i| !hidden.get().contains(i)).collect::<Vec<_>>());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::TP_TITLE()).meta(props.unit).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::TP_GRAIN()).items(split(copy::TP_GRAINS())).value(Prop::bind(move || grain.get())).size(Size::Small)
                        .on_change(move |i: &u32| { grain.set(*i); cx.emit(TrendPanelEvent::Grain(*i)) })
                )
                .child(
                    chart_legend().label(copy::TP_LEGEND()).items(props.series).hidden(copy::TP_HIDDEN())
                        .on_toggle(move |e: &ChartLegendEvent| { let ChartLegendEvent::Toggle(i, on) = e; hidden.update(|h| { h.retain(|x| x != i); if !*on { h.push(*i) } }) })
                )
                .child(
                    line_chart().label(copy::TP_CHART()).ticks(props.ticks).unit(props.unit)
                        .series(Prop::bind(move || props.series.with(|s| shown().into_iter().filter_map(|i| s.get(i as usize).cloned()).collect::<Vec<_>>())))
                        .values(Prop::bind(move || props.values.with(|v| shown().into_iter().filter_map(|i| v.get(i as usize).cloned()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { TrendPanelVariant::Line => LineChartVariant::Line, TrendPanelVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
