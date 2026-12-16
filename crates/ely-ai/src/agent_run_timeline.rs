//! 2546 AgentRunTimeline: an agent run step by step: the run with its time so far, how many steps are done of the total, and each step on a timeline opening to its detail. (compose 20975926)

use ely_nsh_base::{HeadingVariant, ProgressBarVariant, Size, StackVariant, TimelineVariant, heading, progress_bar, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AgentRunTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AgentRunTimelineProps {
    /// The run.
    #[prop(default)]
    pub run: Prop<SharedString>,
    /// Time so far.
    #[prop(default)]
    pub elapsed: Prop<SharedString>,
    /// Each step.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// When each started.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// What each did.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The step running now.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<AgentRunTimelineVariant>,
}

/// The looks of [`AgentRunTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AgentRunTimelineVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`AgentRunTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentRunTimelineEvent {
    /// A step was opened.
    #[args(step)]
    Open(u32),
}

/// an agent run step by step: the run with its time so far, how many steps are done of the total, and each step on a timeline opening to its detail.
#[component]
pub fn AgentRunTimeline(props: AgentRunTimelineProps, cx: Scope<AgentRunTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.run).index(props.elapsed).variant(HeadingVariant::Section)
                )
                .child(
                    progress_bar().label(copy::RT_DONE()).format(copy::RT_PERCENT()).variant(ProgressBarVariant::Scan).size(Size::Small)
                        .value(Prop::bind(move || { let n = props.steps.with(|s| s.len()) as f64; if n <= 0.0 { 0.0 } else { (props.current.get() as f64 / n * 100.0).clamp(0.0, 100.0) } }))
                )
                .child(
                    timeline().label(copy::RT_TITLE()).events(props.steps).times(props.times).details(props.details).now(copy::RT_NOW()).current(props.current)
                        .variant(Prop::bind(move || match props.variant.get() { AgentRunTimelineVariant::Rail => TimelineVariant::Rail, AgentRunTimelineVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(AgentRunTimelineEvent::Open(*i)))
                )
        })
    })
}
