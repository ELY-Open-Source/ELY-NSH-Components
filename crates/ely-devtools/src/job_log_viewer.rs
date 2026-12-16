//! 1180 JobLogViewer: one job's log: its steps down the side with their state, and the chosen step's output filtered by level and kept at the newest line. (compose 82517136)

use ely_nsh_base::{ListVariant, LogViewerVariant, Size, StackVariant, list, log_viewer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`JobLogViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct JobLogViewerProps {
    /// The job's steps.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// Each step: 0 passed, 1 running, 2 failed, 3 skipped.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each step's output, lines as `LEVEL: message`.
    #[prop(default)]
    pub logs: Prop<Vec<SharedString>>,
    /// Console or bare.
    #[prop(default)]
    pub variant: Prop<JobLogViewerVariant>,
}

/// The looks of [`JobLogViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum JobLogViewerVariant {
    /// A console.
    #[default]
    Console,
    /// Bare.
    Bare,
}

/// What a [`JobLogViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum JobLogViewerEvent {
    /// Another step was shown.
    #[args(step)]
    Step(u32),
}

/// one job's log: its steps down the side with their state, and the chosen step's output filtered by level and kept at the newest line.
#[component]
pub fn JobLogViewer(props: JobLogViewerProps, cx: Scope<JobLogViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    list().label(copy::JL_STEPS()).items(props.steps).empty(copy::JL_NONE()).variant(ListVariant::Index).size(Size::Small)
                        .descriptions(Prop::bind(move || props.states.with(|s| s.iter().map(|x| SharedString::from(ely_nsh_base::copy::parts(copy::JL_STATES()).into_iter().nth((*x).min(3) as usize).unwrap_or_default())).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| { at.set(*i); cx.emit(JobLogViewerEvent::Step(*i)) })
                )
                .child(
                    log_viewer().label(copy::JL_LABEL()).placeholder(copy::JL_FILTER_HINT()).levels(split(copy::JL_LEVELS())).follow(copy::JL_FOLLOW()).paused(copy::JL_PAUSED())
                        .lines(Prop::bind(move || props.logs.with(|l| l.get(at.get() as usize).map(|t| t.lines().map(|x| SharedString::from(x.to_string())).collect::<Vec<_>>()).unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { JobLogViewerVariant::Console => LogViewerVariant::Console, JobLogViewerVariant::Bare => LogViewerVariant::Bare }))
                )
        })
    })
}
