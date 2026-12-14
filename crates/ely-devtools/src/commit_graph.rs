//! 1164 CommitGraph: how branches split and meet: each commit plotted by order and branch lane, colored by branch, over the list of messages tagged with their branch. (compose 849b3d11)

use ely_nsh_base::{ListVariant, ScatterChartVariant, Size, StackVariant, list, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommitGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommitGraphProps {
    /// The branch names, one lane each.
    #[prop(default)]
    pub branches: Prop<Vec<SharedString>>,
    /// Each commit's branch, oldest first.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// Each commit's message.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<CommitGraphVariant>,
}

/// The looks of [`CommitGraph`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommitGraphVariant {
    /// Dots.
    #[default]
    Dots,
    /// Bubbles.
    Bubbles,
}

/// What a [`CommitGraph`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommitGraphEvent {
    /// A commit was picked: its index.
    #[args(commit)]
    Select(u32),
}

/// how branches split and meet: each commit plotted by order and branch lane, colored by branch, over the list of messages tagged with their branch.
#[component]
pub fn CommitGraph(props: CommitGraphProps, cx: Scope<CommitGraphEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::CG_LABEL()).series(props.branches).units(split(copy::CG_UNITS()))
                        .points(Prop::bind(move || props.lanes.with(|l| l.iter().enumerate().map(|(i, b)| vec![*b as f64, i as f64 + 1.0, *b as f64 + 1.0, 1.0]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { CommitGraphVariant::Dots => ScatterChartVariant::Scatter, CommitGraphVariant::Bubbles => ScatterChartVariant::Bubble }))
                )
                .child(
                    list().label(copy::CG_COMMITS()).items(props.messages).empty(copy::CG_NONE()).variant(ListVariant::Index).size(Size::Small)
                        .descriptions(Prop::bind(move || props.lanes.with(|l| props.branches.with(|b| l.iter().map(|x| b.get(*x as usize).cloned().unwrap_or_default()).collect::<Vec<_>>()))))
                        .on_select(move |i: &u32| cx.emit(CommitGraphEvent::Select(*i)))
                )
        })
    })
}
