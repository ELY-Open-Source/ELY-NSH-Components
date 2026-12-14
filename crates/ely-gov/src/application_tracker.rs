//! 2418 ApplicationTracker: where an application stands: its case number, a bar of the stages passed, and the stages with their times and notes on a timeline. (compose 13cd6e1b)

use ely_nsh_base::{PanelVariant, ProgressBarVariant, TimelineVariant, panel, progress_bar, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApplicationTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApplicationTrackerProps {
    /// The case number.
    #[prop(default)]
    pub case: Prop<SharedString>,
    /// The stages, first first.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// When each stage was reached.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A note on each stage.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The stage the case is in.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<ApplicationTrackerVariant>,
}

/// The looks of [`ApplicationTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApplicationTrackerVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`ApplicationTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApplicationTrackerEvent {
    /// A stage was opened.
    #[args(stage)]
    Open(u32),
}

/// where an application stands: its case number, a bar of the stages passed, and the stages with their times and notes on a timeline.
#[component]
pub fn ApplicationTracker(props: ApplicationTrackerProps, cx: Scope<ApplicationTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let share = move || { let n = props.stages.with(|s| s.len()).max(1) as f64; (props.current.get() as f64 + 1.0).min(n) / n * 100.0 };
            panel().title(props.case).meta(copy::AT_META()).variant(PanelVariant::Ruled)
                .child(
                    progress_bar().label(copy::AT_PROGRESS()).value(Prop::bind(share)).format(copy::AT_FORMAT()).variant(ProgressBarVariant::Fill)
                )
                .child(
                    timeline().label(copy::AT_STAGES()).events(props.stages).times(props.times).details(props.notes).now(copy::AT_NOW()).current(props.current)
                        .variant(Prop::bind(move || match props.variant.get() { ApplicationTrackerVariant::Rail => TimelineVariant::Rail, ApplicationTrackerVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ApplicationTrackerEvent::Open(*i)))
                )
        })
    })
}
