//! 2214 TechnicianDispatch: sending a technician: who is on shift and free, the open jobs with their places, and a key to assign the chosen technician to the chosen job. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, PresenceAvatarsVariant, RadioGroupVariant, StackVariant, button, presence_avatars, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TechnicianDispatch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TechnicianDispatchProps {
    /// Each technician.
    #[prop(default)]
    pub technicians: Prop<Vec<SharedString>>,
    /// Each technician's presence: 0 free, 1 away, 2 busy, 3 off.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// Each open job.
    #[prop(default)]
    pub jobs: Prop<Vec<SharedString>>,
    /// Each job's place.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<TechnicianDispatchVariant>,
}

/// The looks of [`TechnicianDispatch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TechnicianDispatchVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`TechnicianDispatch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TechnicianDispatchEvent {
    /// A technician was assigned to a job.
    #[args(technician, job)]
    Assign(u32, u32),
}

/// sending a technician: who is on shift and free, the open jobs with their places, and a key to assign the chosen technician to the chosen job.
#[component]
pub fn TechnicianDispatch(props: TechnicianDispatchProps, cx: Scope<TechnicianDispatchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let who = signal(u32::MAX);
            let job = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    presence_avatars().label(copy::TD_CREW()).names(props.technicians).statuses(props.statuses).labels(split(copy::TD_PRESENCE())).max(8u32).variant(PresenceAvatarsVariant::Roster)
                        .on_select(move |i: &u32| who.set(*i))
                )
                .child(
                    radio_group().label(copy::TD_JOBS()).items(props.jobs).hints(props.places).value(Prop::bind(move || job.get()))
                        .variant(Prop::bind(move || match props.variant.get() { TechnicianDispatchVariant::List => RadioGroupVariant::List, TechnicianDispatchVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| job.set(*i))
                )
                .child(
                    button().label(copy::TD_ASSIGN()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || who.get() == u32::MAX)).on_press(move || cx.emit(TechnicianDispatchEvent::Assign(who.get_untracked(), job.get_untracked())))
                )
        })
    })
}
