//! 2194 TrendRecorder: a trend recorder: tags over time as traces, a legend to hide some, and a key to hold the chart. (compose 247baaca)

use ely_nsh_base::{ChartLegendVariant, LineChartVariant, Size, StackVariant, chart_legend, line_chart, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrendRecorder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrendRecorderProps {
    /// Each tag.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Each tag's samples.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The time marks.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The value unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<TrendRecorderVariant>,
}

/// The looks of [`TrendRecorder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrendRecorderVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`TrendRecorder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrendRecorderEvent {
    /// The chart was held or let run.
    #[args(held)]
    Hold(bool),
}

/// a trend recorder: tags over time as traces, a legend to hide some, and a key to hold the chart.
#[component]
pub fn TrendRecorder(props: TrendRecorderProps, cx: Scope<TrendRecorderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            chart_legend().label(copy::TR_LEGEND()).items(props.tags).hidden(copy::TR_HIDDEN()).variant(ChartLegendVariant::Row)
                        )
                        .child(
                            toggle_button().label(copy::TR_HOLD()).size(Size::Small).on_change(move |v: &bool| cx.emit(TrendRecorderEvent::Hold(*v)))
                        )
                )
                .child(
                    line_chart().label(copy::TR_TITLE()).series(props.tags).values(props.values).ticks(props.ticks).unit(props.unit)
                        .variant(Prop::bind(move || match props.variant.get() { TrendRecorderVariant::Line => LineChartVariant::Line, TrendRecorderVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
