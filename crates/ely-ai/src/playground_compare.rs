//! 2587 PlaygroundCompare: one prompt to several models: the prompt box, the answers side by side, and how long each model took. (compose 56501100)

use ely_nsh_base::{BarChartVariant, ComposerVariant, SplitPaneVariant, StackVariant, bar_chart, composer, split_pane, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlaygroundCompare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlaygroundCompareProps {
    /// The two models.
    #[prop(default)]
    pub models: Prop<Vec<SharedString>>,
    /// Each model's answer.
    #[prop(default)]
    pub outputs: Prop<Vec<SharedString>>,
    /// Seconds each took.
    #[prop(default)]
    pub latencies: Prop<Vec<f64>>,
    /// Columns or rows.
    #[prop(default)]
    pub variant: Prop<PlaygroundCompareVariant>,
}

/// The looks of [`PlaygroundCompare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlaygroundCompareVariant {
    /// Columns.
    #[default]
    Columns,
    /// Rows.
    Rows,
}

/// What a [`PlaygroundCompare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaygroundCompareEvent {
    /// The prompt was run.
    #[args(prompt)]
    Run(String),
}

/// one prompt to several models: the prompt box, the answers side by side, and how long each model took.
#[component]
pub fn PlaygroundCompare(props: PlaygroundCompareProps, cx: Scope<PlaygroundCompareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    composer().label(copy::PG_PROMPT()).placeholder(copy::PG_HINT()).labels(split(copy::PG_WORDS())).variant(ComposerVariant::Bar)
                        .on_send(move |v: &String| cx.emit(PlaygroundCompareEvent::Run(v.clone())))
                )
                .child(
                    split_pane().label(copy::PG_HANDLE()).panes(props.models).bodies(props.outputs)
                        .variant(Prop::bind(move || match props.variant.get() { PlaygroundCompareVariant::Columns => SplitPaneVariant::Columns, PlaygroundCompareVariant::Rows => SplitPaneVariant::Rows }))
                )
                .child(
                    bar_chart().label(copy::PG_LATENCY()).series(split(copy::PG_SERIES())).categories(props.models).values(Prop::bind(move || vec![props.latencies.get()])).unit(copy::PG_SECONDS()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
