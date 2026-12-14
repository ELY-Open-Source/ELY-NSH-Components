//! 0856 EncounterTimeline: a patient's encounters on a rail, oldest first, narrowed to visits, admissions or notes, each opening to its detail, with the current stay marked. (compose 3d84b62d)

use ely_nsh_base::{StackVariant, TimelineVariant, segmented_nav, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EncounterTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EncounterTimelineProps {
    /// The encounters.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each was.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each one's detail.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Each one's kind: 0 visit, 1 admission, 2 note.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<EncounterTimelineVariant>,
}

/// The looks of [`EncounterTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EncounterTimelineVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`EncounterTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EncounterTimelineEvent {
    /// An encounter was opened, by index in the full list.
    #[args(encounter)]
    Open(u32),
}

/// a patient's encounters on a rail, oldest first, narrowed to visits, admissions or notes, each opening to its detail, with the current stay marked.
#[component]
pub fn EncounterTimeline(props: EncounterTimelineProps, cx: Scope<EncounterTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let show = signal(0u32);
            let keep = move || props.kinds.with(|k| (0..props.events.with(|e| e.len())).filter(|i| show.get() == 0 || k.get(*i).copied() == Some(show.get() - 1)).collect::<Vec<_>>());
            let pick = move |v: Vec<SharedString>| keep().iter().map(|i| v.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::ET_SHOW()).items(split(copy::ET_KINDS())).current(Prop::bind(move || show.get())).on_change(move |i: &u32| show.set(*i))
                )
                .child(
                    timeline().label(copy::ET_LABEL()).now(copy::ET_NOW())
                        .events(Prop::bind(move || pick(props.events.get()))).times(Prop::bind(move || pick(props.times.get()))).details(Prop::bind(move || pick(props.details.get())))
                        .current(Prop::bind(move || keep().len().saturating_sub(1) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { EncounterTimelineVariant::Rail => TimelineVariant::Rail, EncounterTimelineVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(EncounterTimelineEvent::Open(*at as u32)) } })
                )
        })
    })
}
