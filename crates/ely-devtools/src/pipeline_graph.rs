//! 1178 PipelineGraph: a pipeline run as stages: the stages as steps with how many jobs each holds and the one in progress, then each stage's jobs as a column with their state. (compose 82517136)

use ely_nsh_base::{ListVariant, Size, StackVariant, StepsNavVariant, list, stack, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PipelineGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PipelineGraphProps {
    /// The stages, in order.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// The jobs.
    #[prop(default)]
    pub jobs: Prop<Vec<SharedString>>,
    /// Each job's stage.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// Each job: 0 passed, 1 running, 2 failed, 3 queued.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Steps in a row or a column.
    #[prop(default)]
    pub variant: Prop<PipelineGraphVariant>,
}

/// The looks of [`PipelineGraph`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PipelineGraphVariant {
    /// A row of steps.
    #[default]
    Row,
    /// A column of steps.
    Column,
}

/// What a [`PipelineGraph`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PipelineGraphEvent {
    /// A job was opened: its index.
    #[args(job)]
    Job(u32),
}

/// a pipeline run as stages: the stages as steps with how many jobs each holds and the one in progress, then each stage's jobs as a column with their state.
#[component]
pub fn PipelineGraph(props: PipelineGraphProps, cx: Scope<PipelineGraphEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let word = |i: u32| SharedString::from(ely_nsh_base::copy::parts(copy::PG_STATES()).into_iter().nth(i.min(3) as usize).unwrap_or_default());
            let jobs_in = move |s: usize| props.lanes.with(|l| l.iter().enumerate().filter(|(_, x)| **x as usize == s).map(|(i, _)| i).collect::<Vec<_>>());
            let live = move || props.stages.with(|g| (0..g.len()).position(|s| props.states.with(|st| jobs_in(s).iter().any(|i| st.get(*i).copied().unwrap_or(3) != 0))).unwrap_or(g.len().saturating_sub(1)) as u32);
            let board = dynamic(move || stack().variant(StackVariant::Row).children(props.stages.get().into_iter().enumerate().map(move |(s, name)| { let at = jobs_in(s);
                list().label(name).empty(copy::PG_EMPTY()).size(Size::Small).variant(ListVariant::Rows)
                    .items(props.jobs.with(|j| at.iter().map(|i| j.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>()))
                    .descriptions(props.states.with(|st| at.iter().map(|i| word(st.get(*i).copied().unwrap_or(3))).collect::<Vec<_>>()))
                    .on_select(move |i: &u32| { if let Some(x) = at.get(*i as usize) { cx.emit(PipelineGraphEvent::Job(*x as u32)) } }) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    steps_nav().label(copy::PG_LABEL()).steps(props.stages).current(Prop::bind(live)).step(copy::PG_STEP()).done(copy::PG_DONE())
                        .descriptions(Prop::bind(move || props.stages.with(|g| (0..g.len()).map(|s| SharedString::from(copy::PG_JOBS().replace("{n}", &jobs_in(s).len().to_string()))).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { PipelineGraphVariant::Row => StepsNavVariant::Row, PipelineGraphVariant::Column => StepsNavVariant::Column }))
                )
                .child(
                    board
                )
        })
    })
}
