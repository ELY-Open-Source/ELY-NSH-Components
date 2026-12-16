//! 0949 LearningPath: a track of courses toward a goal: the goal and how far along it is, then each course in order on a rail with its length, the one being taken marked, and its state when opened. (compose 06b0671c)

use ely_nsh_base::{HeadingVariant, ProgressBarVariant, StackVariant, TimelineVariant, heading, progress_bar, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LearningPath`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LearningPathProps {
    /// The goal the path leads to.
    #[prop(default)]
    pub goal: Prop<SharedString>,
    /// The courses in order.
    #[prop(default)]
    pub courses: Prop<Vec<SharedString>>,
    /// Each course's length.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// Each course's state.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// The course being taken.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<LearningPathVariant>,
}

/// The looks of [`LearningPath`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LearningPathVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`LearningPath`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LearningPathEvent {
    /// A course was opened.
    #[args(course)]
    Select(u32),
}

/// a track of courses toward a goal: the goal and how far along it is, then each course in order on a rail with its length, the one being taken marked, and its state when opened.
#[component]
pub fn LearningPath(props: LearningPathProps, cx: Scope<LearningPathEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let share = move || { let n = props.courses.with(|c| c.len()).max(1) as f64; props.current.get() as f64 / n * 100.0 };
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.goal).variant(HeadingVariant::Title)
                )
                .child(
                    progress_bar().label(copy::PA_PROGRESS()).value(Prop::bind(share)).format(copy::PA_FORMAT()).variant(ProgressBarVariant::Scan)
                )
                .child(
                    timeline().label(copy::PA_LABEL()).events(props.courses).times(props.lengths).details(props.states).now(copy::PA_NOW()).current(props.current)
                        .variant(Prop::bind(move || match props.variant.get() { LearningPathVariant::Rail => TimelineVariant::Rail, LearningPathVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(LearningPathEvent::Select(*i)))
                )
        })
    })
}
