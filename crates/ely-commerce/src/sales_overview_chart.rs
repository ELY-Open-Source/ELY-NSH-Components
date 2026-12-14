//! 0685 SalesOverviewChart: sales against the period before as two traces over a range picked on a segment, each trace hidden or shown from the legend. (compose bb3b4726)

use ely_nsh_base::{ChartLegendEvent, ChartLegendVariant, LineChartVariant, PanelVariant, Size, chart_legend, line_chart, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SalesOverviewChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SalesOverviewChartProps {
    /// Sales this period.
    #[prop(default)]
    pub current: Prop<Vec<f64>>,
    /// Sales the period before.
    #[prop(default)]
    pub previous: Prop<Vec<f64>>,
    /// The points along the bottom.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<SalesOverviewChartVariant>,
}

/// The looks of [`SalesOverviewChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SalesOverviewChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`SalesOverviewChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SalesOverviewChartEvent {
    /// Another range was picked.
    #[args(range)]
    Range(u32),
}

/// sales against the period before as two traces over a range picked on a segment, each trace hidden or shown from the legend.
#[component]
pub fn SalesOverviewChart(props: SalesOverviewChartProps, cx: Scope<SalesOverviewChartEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let range = signal(1u32);
            let hidden = signal(Vec::<u32>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || { let all = [props.current.get(), props.previous.get()]; let h = hidden.get();
                (0..2u32).filter(|i| !h.contains(i)).map(|i| all[i as usize].clone()).collect::<Vec<_>>() };
            let names = move || { let h = hidden.get(); split(copy::SV_SERIES()).into_iter().enumerate().filter(|(i, _)| !h.contains(&(*i as u32))).map(|(_, n)| n).collect::<Vec<_>>() };
            panel().title(copy::SV_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::SV_RANGE()).items(split(copy::SV_RANGES())).value(Prop::bind(move || range.get())).size(Size::Small)
                        .on_change(move |i: &u32| { range.set(*i); cx.emit(SalesOverviewChartEvent::Range(*i)) })
                )
                .child(
                    line_chart().label(copy::SV_TITLE()).series(Prop::bind(names)).values(Prop::bind(shown)).ticks(props.ticks).unit(props.unit)
                        .variant(Prop::bind(move || match props.variant.get() { SalesOverviewChartVariant::Line => LineChartVariant::Line, SalesOverviewChartVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    chart_legend().label(copy::SV_LEGEND()).items(split(copy::SV_SERIES())).hidden(copy::SV_HIDDEN()).variant(ChartLegendVariant::Row)
                        .on_toggle(move |e: &ChartLegendEvent| { let ChartLegendEvent::Toggle(i, on) = e; hidden.update(|h| { h.retain(|x| x != i); if !*on { h.push(*i) } }) })
                )
        })
    })
}
