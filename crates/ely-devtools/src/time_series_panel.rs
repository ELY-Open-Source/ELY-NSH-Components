//! 1198 TimeSeriesPanel: a dashboard panel: a title with the latest reading, a legend that hides and shows series, a menu to edit, copy or remove the panel, and the traces. (compose 82517136)

use ely_nsh_base::{ChartLegendEvent, ChartLegendVariant, LineChartVariant, MenuEvent, MenuVariant, PanelVariant, StackVariant, chart_legend, line_chart, menu, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TimeSeriesPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TimeSeriesPanelProps {
    /// The panel's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The series names.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// The time of each sample.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Each series' samples.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Ruled or ink.
    #[prop(default)]
    pub variant: Prop<TimeSeriesPanelVariant>,
}

/// The looks of [`TimeSeriesPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimeSeriesPanelVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
}

/// What a [`TimeSeriesPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimeSeriesPanelEvent {
    /// A menu action: 0 edit, 1 duplicate, 2 remove.
    #[args(action)]
    Action(u32),
}

/// a dashboard panel: a title with the latest reading, a legend that hides and shows series, a menu to edit, copy or remove the panel, and the traces.
#[component]
pub fn TimeSeriesPanel(props: TimeSeriesPanelProps, cx: Scope<TimeSeriesPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let hidden = signal(Vec::<u32>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.series.with(|s| (0..s.len() as u32).filter(|i| hidden.with(|h| !h.contains(i))).collect::<Vec<_>>());
            panel().title(props.title)
                .meta(Prop::bind(move || props.values.with(|v| shown().first().and_then(|i| v.get(*i as usize)).and_then(|s| s.last()).map(|x| SharedString::from(format!("{x:.1} {}", props.unit.get()))).unwrap_or_default())))
                .variant(Prop::bind(move || match props.variant.get() { TimeSeriesPanelVariant::Ruled => PanelVariant::Ruled, TimeSeriesPanelVariant::Ink => PanelVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            chart_legend().label(copy::TS_LEGEND()).items(props.series).hidden(copy::TS_HIDDEN()).variant(ChartLegendVariant::Row)
                                .on_toggle(move |e: &ChartLegendEvent| { let ChartLegendEvent::Toggle(i, show) = e; hidden.update(|h| if *show { h.retain(|x| x != i) } else if !h.contains(i) { h.push(*i) }) })
                        )
                        .child(
                            menu().label(copy::TS_MENU()).trigger(copy::TS_MORE()).groups(vec![SharedString::default()]).items(vec![split(copy::TS_ACTIONS())]).shortcuts(Vec::<Vec<SharedString>>::new()).disabled(Vec::<SharedString>::new())
                                .danger(ely_nsh_base::copy::parts(copy::TS_ACTIONS()).into_iter().skip(2).map(SharedString::from).collect::<Vec<_>>()).variant(MenuVariant::Button)
                                .on_select(move |e: &MenuEvent| { let MenuEvent::Select(_, i) = e; cx.emit(TimeSeriesPanelEvent::Action(*i)) })
                        )
                )
                .child(
                    line_chart().label(props.title).ticks(props.ticks).unit(props.unit).variant(LineChartVariant::Line)
                        .series(Prop::bind(move || props.series.with(|s| shown().into_iter().map(|i| s[i as usize].clone()).collect::<Vec<_>>())))
                        .values(Prop::bind(move || props.values.with(|v| shown().into_iter().map(|i| v.get(i as usize).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                )
        })
    })
}
