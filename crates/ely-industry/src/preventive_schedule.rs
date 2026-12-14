//! 2209 PreventiveSchedule: planned maintenance on a timeline: each task as a bar from its start for its length in days, and today marked. (compose 0b56c0d9)

use ely_nsh_base::{GanttChartVariant, HeadingVariant, StackVariant, gantt_chart, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PreventiveSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PreventiveScheduleProps {
    /// Each task.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// Each task's start day.
    #[prop(default)]
    pub starts: Prop<Vec<u32>>,
    /// Each task's length in days.
    #[prop(default)]
    pub days: Prop<Vec<u32>>,
    /// Today.
    #[prop(default)]
    pub today: Prop<u32>,
    /// Bars or ruled.
    #[prop(default)]
    pub variant: Prop<PreventiveScheduleVariant>,
}

/// The looks of [`PreventiveSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PreventiveScheduleVariant {
    /// Bars.
    #[default]
    Bars,
    /// Ruled.
    Ruled,
}

/// What a [`PreventiveSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PreventiveScheduleEvent {
    /// A task was opened.
    #[args(task)]
    Open(u32),
}

/// planned maintenance on a timeline: each task as a bar from its start for its length in days, and today marked.
#[component]
pub fn PreventiveSchedule(props: PreventiveScheduleProps, cx: Scope<PreventiveScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::PS_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::PS_DUE().replace("{n}", &props.starts.with(|s| s.iter().filter(|d| **d <= props.today.get() + 7 && **d >= props.today.get()).count()).to_string()))))
                )
                .child(
                    gantt_chart().label(copy::PS_TITLE()).tasks(props.tasks).starts(props.starts).durations(props.days).today(props.today).marks(split(copy::PS_MARKS())).bar(copy::PS_BAR())
                        .variant(Prop::bind(move || match props.variant.get() { PreventiveScheduleVariant::Bars => GanttChartVariant::Bars, PreventiveScheduleVariant::Ruled => GanttChartVariant::Ruled }))
                        .on_select(move |i: &u32| cx.emit(PreventiveScheduleEvent::Open(*i)))
                )
        })
    })
}
