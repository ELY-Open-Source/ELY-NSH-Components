//! 2572 RetrievalDebugger: why retrieval found what it found: the query, each chunk's score as a bar against the cut-off, a slider to move the cut-off, and the chunks kept and dropped. (compose 56501100)

use ely_nsh_base::{BarChartVariant, NumberRange, Size, StackVariant, bar_chart, data_table, search_field, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RetrievalDebugger`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RetrievalDebuggerProps {
    /// The query.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// Each chunk found.
    #[prop(default)]
    pub chunks: Prop<Vec<SharedString>>,
    /// Each chunk's score, 0 to 1.
    #[prop(default)]
    pub scores: Prop<Vec<f64>>,
    /// The cut-off score.
    #[prop(default)]
    pub threshold: Prop<f64>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<RetrievalDebuggerVariant>,
}

/// The looks of [`RetrievalDebugger`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RetrievalDebuggerVariant {
    /// Grouped.
    #[default]
    Grouped,
    /// Stacked.
    Stacked,
}

/// What a [`RetrievalDebugger`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RetrievalDebuggerEvent {
    /// The query was run.
    #[args(query)]
    Query(String),
    /// The cut-off was moved.
    #[args(cutoff)]
    Threshold(f64),
}

/// why retrieval found what it found: the query, each chunk's score as a bar against the cut-off, a slider to move the cut-off, and the chunks kept and dropped.
#[component]
pub fn RetrievalDebugger(props: RetrievalDebuggerProps, cx: Scope<RetrievalDebuggerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cut = signal(props.threshold.get_untracked());
            effect(move || cut.set(props.threshold.get()));
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::RD_QUERY()).value(props.query).placeholder(copy::RD_HINT()).clear(copy::RD_CLEAR()).size(Size::Small)
                        .on_submit(move |q: &String| cx.emit(RetrievalDebuggerEvent::Query(q.clone())))
                )
                .child(
                    bar_chart().label(copy::RD_SCORES()).series(split(copy::RD_SERIES())).unit(copy::RD_UNIT())
                        .categories(Prop::bind(move || props.chunks.with(|c| (1..=c.len()).map(|n| SharedString::from(copy::RD_RANK().replace("{n}", &n.to_string()))).collect::<Vec<_>>())))
                        .values(Prop::bind(move || { let t = cut.get(); vec![props.scores.get(), props.scores.with(|s| s.iter().map(|_| t).collect::<Vec<_>>())] }))
                        .variant(Prop::bind(move || match props.variant.get() { RetrievalDebuggerVariant::Grouped => BarChartVariant::Grouped, RetrievalDebuggerVariant::Stacked => BarChartVariant::Stacked }))
                )
                .child(
                    slider().label(copy::RD_CUT()).value(Prop::bind(move || vec![cut.get()])).range(NumberRange::new(0.0, 1.0, 0.01)).format(copy::RD_FORMAT())
                        .on_change(move |v: &Vec<f64>| if let Some(&t) = v.first() { cut.set(t); cx.emit(RetrievalDebuggerEvent::Threshold(t)) })
                )
                .child(
                    data_table().label(copy::RD_TABLE()).columns(split(copy::RD_COLUMNS())).empty(copy::RD_EMPTY()).sort(copy::RD_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || { let t = cut.get(); props.chunks.with(|c| c.iter().enumerate().map(|(i, x)| { let s = props.scores.with(|v| v.get(i).copied().unwrap_or(0.0));
                        vec![SharedString::from((i + 1).to_string()), x.clone(), SharedString::from(format!("{s:.2}")), SharedString::from(if s >= t { copy::RD_KEPT() } else { copy::RD_DROPPED() })] }).collect::<Vec<_>>()) }))
                )
        })
    })
}
