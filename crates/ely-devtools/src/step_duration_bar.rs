//! 1181 StepDurationBar: where a job's time went: the total as a stat, and each step as a bar laid end to end on a seconds scale. (compose 849b3d11)

use ely_nsh_base::{GanttChartVariant, StackVariant, gantt_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StepDurationBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StepDurationBarProps {
    /// The steps, in order.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// Each step's duration in seconds.
    #[prop(default)]
    pub seconds: Prop<Vec<u32>>,
    /// Bars or ruled.
    #[prop(default)]
    pub variant: Prop<StepDurationBarVariant>,
}

/// The looks of [`StepDurationBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepDurationBarVariant {
    /// Bars.
    #[default]
    Bars,
    /// Ruled.
    Ruled,
}

/// What a [`StepDurationBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepDurationBarEvent {
    /// A step's bar was pressed.
    #[args(step)]
    Select(u32),
}

/// where a job's time went: the total as a stat, and each step as a bar laid end to end on a seconds scale.
#[component]
pub fn StepDurationBar(props: StepDurationBarProps, cx: Scope<StepDurationBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let starts = move || props.seconds.with(|s| s.iter().scan(1u32, |at, d| { let x = *at; *at += d.max(&1); Some(x) }).collect::<Vec<_>>());
            let total = move || props.seconds.with(|s| s.iter().sum::<u32>());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::SD_TOTAL()).delta("").up("").down("").period("").trend(Vec::<f32>::new())
                        .value(Prop::bind(move || SharedString::from(copy::SD_SECONDS().replace("{n}", &total().to_string()))))
                )
                .child(
                    gantt_chart().label(copy::SD_LABEL()).tasks(props.steps).starts(Prop::bind(starts)).today(0).marks(split(copy::SD_MARKS())).bar(copy::SD_BAR())
                        .durations(Prop::bind(move || props.seconds.with(|s| s.iter().map(|d| *d.max(&1)).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { StepDurationBarVariant::Bars => GanttChartVariant::Bars, StepDurationBarVariant::Ruled => GanttChartVariant::Ruled }))
                        .on_select(move |i: &u32| cx.emit(StepDurationBarEvent::Select(*i)))
                )
        })
    })
}
