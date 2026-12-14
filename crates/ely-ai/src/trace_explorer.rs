//! 2635 TraceExplorer: one trace: each span as a bar on a time line from when it started for how long, and the attributes of the span picked. (compose 56501100)

use ely_nsh_base::{GanttChartVariant, JsonViewerVariant, StackVariant, gantt_chart, json_viewer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TraceExplorer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TraceExplorerProps {
    /// Each span.
    #[prop(default)]
    pub spans: Prop<Vec<SharedString>>,
    /// Each span's start, in tens of milliseconds from 1.
    #[prop(default)]
    pub starts: Prop<Vec<u32>>,
    /// Each span's length, in tens of milliseconds.
    #[prop(default)]
    pub durations: Prop<Vec<u32>>,
    /// Each span's attributes as JSON.
    #[prop(default)]
    pub attributes: Prop<Vec<SharedString>>,
    /// Bars or ruled.
    #[prop(default)]
    pub variant: Prop<TraceExplorerVariant>,
}

/// The looks of [`TraceExplorer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TraceExplorerVariant {
    /// Bars.
    #[default]
    Bars,
    /// Ruled.
    Ruled,
}

/// What a [`TraceExplorer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TraceExplorerEvent {
    /// A span was opened.
    #[args(span)]
    Open(u32),
}

/// one trace: each span as a bar on a time line from when it started for how long, and the attributes of the span picked.
#[component]
pub fn TraceExplorer(props: TraceExplorerProps, cx: Scope<TraceExplorerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    gantt_chart().label(copy::TE_TITLE()).tasks(props.spans).starts(props.starts).durations(props.durations).today(0u32).marks(split(copy::TE_MARKS())).bar(copy::TE_BAR())
                        .variant(Prop::bind(move || match props.variant.get() { TraceExplorerVariant::Bars => GanttChartVariant::Bars, TraceExplorerVariant::Ruled => GanttChartVariant::Ruled }))
                        .on_select(move |i: &u32| { pick.set(*i); cx.emit(TraceExplorerEvent::Open(*i)) })
                )
                .child(
                    json_viewer().label(copy::TE_ATTRS()).expand(copy::TE_EXPAND()).collapse(copy::TE_COLLAPSE()).copy(copy::TE_COPY()).copied(copy::TE_COPIED()).variant(JsonViewerVariant::Tree)
                        .source(Prop::bind(move || props.attributes.with(|a| a.get(pick.get() as usize).cloned().unwrap_or_default())))
                )
        })
    })
}
