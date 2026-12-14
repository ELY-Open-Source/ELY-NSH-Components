//! 2463 VolunteerRoster: the volunteer roster: a field to find a volunteer, the volunteers with their skill, and the chosen volunteer's card with their hours and a call key. (compose 13cd6e1b)

use ely_nsh_base::{Size, StackVariant, UserCardVariant, list, search_field, stack, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VolunteerRoster`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VolunteerRosterProps {
    /// The volunteers.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each volunteer's skill.
    #[prop(default)]
    pub skills: Prop<Vec<SharedString>>,
    /// Each volunteer's hours this month.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Each volunteer: 0 free, 1 away, 2 on a task, 3 off.
    #[prop(default)]
    pub presence: Prop<Vec<u32>>,
    /// A card or a hover card.
    #[prop(default)]
    pub variant: Prop<VolunteerRosterVariant>,
}

/// The looks of [`VolunteerRoster`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VolunteerRosterVariant {
    /// A card.
    #[default]
    Card,
    /// A hover card.
    Hover,
}

/// What a [`VolunteerRoster`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VolunteerRosterEvent {
    /// A volunteer was called.
    #[args(volunteer)]
    Call(u32),
}

/// the volunteer roster: a field to find a volunteer, the volunteers with their skill, and the chosen volunteer's card with their hours and a call key.
#[component]
pub fn VolunteerRoster(props: VolunteerRosterProps, cx: Scope<VolunteerRosterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(SharedString::default());
            let at = signal(0usize);
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let shown = move || { let q = query.get().to_lowercase(); props.names.with(|n| (0..n.len()).filter(|i| n[*i].to_lowercase().contains(&q) || props.skills.with(|s| cell(s, *i).to_lowercase().contains(&q))).collect::<Vec<_>>()) };
            let pick = |v: &Vec<SharedString>, ix: Vec<usize>| ix.into_iter().map(|i| v.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::VR_FIND()).value(Prop::bind(move || query.get())).placeholder(copy::VR_FIND_HINT()).clear(copy::VR_CLEAR()).size(Size::Small)
                        .on_change(move |v: &String| query.set(SharedString::from(v.clone())))
                )
                .child(
                    list().label(copy::VR_LIST()).items(Prop::bind(move || props.names.with(|n| pick(n, shown())))).descriptions(Prop::bind(move || props.skills.with(|s| pick(s, shown())))).empty(copy::VR_NONE()).size(Size::Small)
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { at.set(*n) })
                )
                .child(
                    user_card().name(Prop::bind(move || props.names.with(|n| cell(n, at.get())))).bio(Prop::bind(move || props.skills.with(|s| cell(s, at.get())))).stats(split(copy::VR_STATS()))
                        .values(Prop::bind(move || vec![props.hours.with(|h| cell(h, at.get()))])).labels(split(copy::VR_CARD())).presence(Prop::bind(move || props.presence.with(|p| p.get(at.get()).copied().unwrap_or(3))))
                        .variant(Prop::bind(move || match props.variant.get() { VolunteerRosterVariant::Card => UserCardVariant::Card, VolunteerRosterVariant::Hover => UserCardVariant::Hover }))
                        .on_call(move || cx.emit(VolunteerRosterEvent::Call(at.get() as u32)))
                )
        })
    })
}
