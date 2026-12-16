//! 0926 RemoteMonitoringPanel: a clinician's view of patients monitored at home: a count per status, the patients with status lamps, and each one's latest heart rate, blood pressure, oxygen and glucose, narrowed to those that need attention. (compose 7c58d73b)

use ely_nsh_base::{DataTableVariant, KpiStripVariant, PresenceAvatarsVariant, Size, StackVariant, data_table, kpi_strip, presence_avatars, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RemoteMonitoringPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RemoteMonitoringPanelProps {
    /// The patients.
    #[prop(default)]
    pub patients: Prop<Vec<SharedString>>,
    /// Each one's status: 0 stable, 1 watch, 2 alert.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// Each one's latest heart rate, blood pressure, oxygen, glucose.
    #[prop(default)]
    pub latest: Prop<Vec<Vec<SharedString>>>,
    /// Stacked or roster avatars.
    #[prop(default)]
    pub variant: Prop<RemoteMonitoringPanelVariant>,
}

/// The looks of [`RemoteMonitoringPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RemoteMonitoringPanelVariant {
    /// Stacked avatars.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`RemoteMonitoringPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RemoteMonitoringPanelEvent {
    /// A patient was opened, by index in the full list.
    #[args(patient)]
    Open(u32),
}

/// a clinician's view of patients monitored at home: a count per status, the patients with status lamps, and each one's latest heart rate, blood pressure, oxygen and glucose, narrowed to those that need attention.
#[component]
pub fn RemoteMonitoringPanel(props: RemoteMonitoringPanelProps, cx: Scope<RemoteMonitoringPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let only = signal(0u32);
            let keep = move || props.statuses.with(|s| (0..s.len()).filter(|i| only.get() == 0 || s[*i] > 0).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::RM_COUNTS()).items(split(copy::RM_STATUSES())).variant(KpiStripVariant::Ink)
                        .values(Prop::bind(move || (0..3).map(|k| SharedString::from(props.statuses.with(|s| s.iter().filter(|x| **x == k).count()).to_string())).collect::<Vec<_>>()))
                )
                .child(
                    presence_avatars().label(copy::RM_PATIENTS()).names(props.patients).labels(split(copy::RM_AVATAR_WORDS())).max(8)
                        .statuses(Prop::bind(move || props.statuses.with(|s| s.iter().map(|x| match x { 0 => 0, 1 => 1, _ => 2 }).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { RemoteMonitoringPanelVariant::Stack => PresenceAvatarsVariant::Stack, RemoteMonitoringPanelVariant::Roster => PresenceAvatarsVariant::Roster }))
                )
                .child(
                    segmented_control().label(copy::RM_SHOW()).items(split(copy::RM_FILTERS())).value(Prop::bind(move || only.get())).on_change(move |i: &u32| only.set(*i)).size(Size::Small)
                )
                .child(
                    data_table().label(copy::RM_TABLE()).columns(split(copy::RM_COLUMNS())).empty(copy::RM_EMPTY()).variant(DataTableVariant::Striped)
                        .rows(Prop::bind(move || { let words = split(copy::RM_STATUSES()); let k = keep(); props.patients.with(|p| k.iter().map(|i| { let mut row = vec![p[*i].clone(), words[props.statuses.with(|s| s[*i].min(2)) as usize].clone()]; row.extend(props.latest.with(|l| l.get(*i).cloned().unwrap_or_default())); row }).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(RemoteMonitoringPanelEvent::Open(*at as u32)) } })
                )
        })
    })
}
