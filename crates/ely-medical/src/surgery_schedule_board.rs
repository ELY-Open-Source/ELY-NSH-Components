//! 0872 SurgeryScheduleBoard: the operating theatre's day: each case as a bar from its start hour for its length, the current hour marked, theatres picked one at a time, and a case opening its detail. (compose 7c58d73b)

use ely_nsh_base::{GanttChartVariant, StackVariant, gantt_chart, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SurgeryScheduleBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SurgeryScheduleBoardProps {
    /// The theatres.
    #[prop(default)]
    pub theatres: Prop<Vec<SharedString>>,
    /// Each case: theatre index, start hour, hours, procedure and surgeon.
    #[prop(default)]
    pub cases: Prop<Vec<Vec<SharedString>>>,
    /// The current hour; 0 draws no mark.
    #[prop(default)]
    pub now: Prop<u32>,
    /// Bars or ruled.
    #[prop(default)]
    pub variant: Prop<SurgeryScheduleBoardVariant>,
}

/// The looks of [`SurgeryScheduleBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SurgeryScheduleBoardVariant {
    /// Bars.
    #[default]
    Bars,
    /// Ruled.
    Ruled,
}

/// What a [`SurgeryScheduleBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SurgeryScheduleBoardEvent {
    /// A case was opened, by index in the full list.
    #[args(case_index)]
    Open(u32),
}

/// the operating theatre's day: each case as a bar from its start hour for its length, the current hour marked, theatres picked one at a time, and a case opening its detail.
#[component]
pub fn SurgeryScheduleBoard(props: SurgeryScheduleBoardProps, cx: Scope<SurgeryScheduleBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let room = signal(0u32);
            let keep = move || props.cases.with(|c| (0..c.len()).filter(|i| c[*i].first().and_then(|t| t.parse::<u32>().ok()) == Some(room.get())).collect::<Vec<_>>());
            let col = move |n: usize| { let k = keep(); props.cases.with(|c| k.iter().map(|i| c[*i].get(n).and_then(|x| x.parse::<u32>().ok()).unwrap_or(1)).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::SB_THEATRE()).items(props.theatres).current(Prop::bind(move || room.get())).on_change(move |i: &u32| room.set(*i))
                )
                .child(
                    gantt_chart().label(copy::SB_LABEL()).today(props.now).marks(Prop::bind(move || ely_nsh_base::copy::parts(copy::SB_MARKS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).bar(copy::SB_BAR())
                        .tasks(Prop::bind(move || { let k = keep(); props.cases.with(|c| k.iter().map(|i| c[*i].get(3).cloned().unwrap_or_default()).collect::<Vec<_>>()) }))
                        .starts(Prop::bind(move || col(1))).durations(Prop::bind(move || col(2)))
                        .variant(Prop::bind(move || match props.variant.get() { SurgeryScheduleBoardVariant::Bars => GanttChartVariant::Bars, SurgeryScheduleBoardVariant::Ruled => GanttChartVariant::Ruled }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(SurgeryScheduleBoardEvent::Open(*at as u32)) } })
                )
        })
    })
}
