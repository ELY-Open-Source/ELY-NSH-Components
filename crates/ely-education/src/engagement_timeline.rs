//! 1041 EngagementTimeline: how active learners were over a term: daily active learners as a line, the term's milestones on a rail with their dates, and the milestone chosen marked on both. (compose 06b0671c)

use ely_nsh_base::{LineChartVariant, StackVariant, TimelineVariant, line_chart, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EngagementTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EngagementTimelineProps {
    /// The day labels.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Active learners each day.
    #[prop(default)]
    pub active: Prop<Vec<f64>>,
    /// The term's milestones.
    #[prop(default)]
    pub milestones: Prop<Vec<SharedString>>,
    /// Each milestone's date.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// What happened to activity around it.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Area or line.
    #[prop(default)]
    pub variant: Prop<EngagementTimelineVariant>,
}

/// The looks of [`EngagementTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EngagementTimelineVariant {
    /// An area.
    #[default]
    Area,
    /// A line.
    Line,
}

/// What a [`EngagementTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EngagementTimelineEvent {
    /// A milestone was chosen.
    #[args(milestone)]
    Select(u32),
}

/// how active learners were over a term: daily active learners as a line, the term's milestones on a rail with their dates, and the milestone chosen marked on both.
#[component]
pub fn EngagementTimeline(props: EngagementTimelineProps, cx: Scope<EngagementTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    line_chart().label(copy::EG_ACTIVE()).series(split(copy::EG_SERIES())).values(Prop::bind(move || vec![props.active.get()])).ticks(props.days).unit(copy::EG_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { EngagementTimelineVariant::Area => LineChartVariant::Area, EngagementTimelineVariant::Line => LineChartVariant::Line }))
                )
                .child(
                    timeline().label(copy::EG_MILESTONES()).events(props.milestones).times(props.dates).details(props.notes).now(copy::EG_CHOSEN()).current(Prop::bind(move || at.get())).variant(TimelineVariant::Ledger)
                        .on_select(move |i: &u32| { at.set(*i); cx.emit(EngagementTimelineEvent::Select(*i)) })
                )
        })
    })
}
