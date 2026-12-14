//! 2315 CrewLocations: field crews: who is out and their status, and where each is, the job and the time to arrive, a crew to send. (compose df1b3680)

use ely_nsh_base::{PresenceAvatarsVariant, Size, StackVariant, data_table, presence_avatars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CrewLocations`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CrewLocationsProps {
    /// Each crew.
    #[prop(default)]
    pub crews: Prop<Vec<SharedString>>,
    /// Each crew's status: 0 free, 1 travelling, 2 on a job, 3 off.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// Where each crew is.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Each crew's job.
    #[prop(default)]
    pub jobs: Prop<Vec<SharedString>>,
    /// Each crew's time to arrive.
    #[prop(default)]
    pub etas: Prop<Vec<SharedString>>,
    /// A stack or a roster.
    #[prop(default)]
    pub variant: Prop<CrewLocationsVariant>,
}

/// The looks of [`CrewLocations`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CrewLocationsVariant {
    /// A stack.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`CrewLocations`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CrewLocationsEvent {
    /// A crew was picked to send.
    #[args(crew)]
    Send(u32),
}

/// field crews: who is out and their status, and where each is, the job and the time to arrive, a crew to send.
#[component]
pub fn CrewLocations(props: CrewLocationsProps, cx: Scope<CrewLocationsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let rows = move || props.crews.with(|c| c.iter().enumerate().map(|(i, n)| vec![n.clone(), props.places.with(|p| cell(p, i)), props.jobs.with(|j| cell(j, i)), props.etas.with(|e| cell(e, i))]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    presence_avatars().label(copy::CR_TITLE()).names(props.crews).statuses(props.statuses).labels(split(copy::CR_WORDS())).max(6)
                        .variant(Prop::bind(move || match props.variant.get() { CrewLocationsVariant::Stack => PresenceAvatarsVariant::Stack, CrewLocationsVariant::Roster => PresenceAvatarsVariant::Roster }))
                )
                .child(
                    data_table().label(copy::CR_TABLE()).columns(split(copy::CR_COLUMNS())).rows(Prop::bind(rows)).empty(copy::CR_EMPTY()).sort(copy::CR_SORT()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(CrewLocationsEvent::Send(*i)))
                )
        })
    })
}
