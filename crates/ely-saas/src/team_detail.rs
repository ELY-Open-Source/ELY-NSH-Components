//! 1088 TeamDetail: one team: its name and size, then tabs for the people with their presence, the projects it owns, and its settings with a key to leave. (compose ffc44666)

use ely_nsh_base::{BadgeVariant, HeadingVariant, PresenceAvatarsVariant, Size, StackVariant, TabsVariant, badge, heading, inline_confirm, list, presence_avatars, stack, switch, tabs};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TeamDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TeamDetailProps {
    /// The team.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its people.
    #[prop(default)]
    pub members: Prop<Vec<SharedString>>,
    /// Each person's presence: 0 online, 1 away, 2 busy, 3 offline.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// The projects it owns.
    #[prop(default)]
    pub projects: Prop<Vec<SharedString>>,
    /// Underlined or folder tabs.
    #[prop(default)]
    pub variant: Prop<TeamDetailVariant>,
}

/// The looks of [`TeamDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TeamDetailVariant {
    /// Underlined tabs.
    #[default]
    Underline,
    /// Folder tabs.
    Folder,
}

/// What a [`TeamDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TeamDetailEvent {
    /// Another tab was chosen.
    #[args(tab)]
    Tab(u32),
    /// Leaving the team was asked for.
    Leave,
}

/// one team: its name and size, then tabs for the people with their presence, the projects it owns, and its settings with a key to leave.
#[component]
pub fn TeamDetail(props: TeamDetailProps, cx: Scope<TeamDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tab = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pane = dynamic(move || match tab.get() {
                0 => presence_avatars().label(copy::TD_PEOPLE()).names(props.members.get()).statuses(props.statuses.get()).labels(split(copy::TD_PRESENCE())).max(12).variant(PresenceAvatarsVariant::Roster).into_element(),
                1 => list().label(copy::TD_PROJECTS()).items(props.projects.get()).empty(copy::TD_NO_PROJECTS()).size(Size::Small).into_element(),
                _ => stack().variant(StackVariant::Column)
                    .child(switch().label(copy::TD_PRIVATE()).hint(copy::TD_PRIVATE_HINT()).on(copy::TD_ON()).off(copy::TD_OFF()).size(Size::Small))
                    .child(inline_confirm().action(copy::TD_LEAVE()).prompt(copy::TD_SURE()).confirm(copy::TD_YES()).cancel(copy::TD_NO()).done(copy::TD_LEFT()).on_confirm(move || cx.emit(TeamDetailEvent::Leave)))
                    .into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Title)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(copy::TD_COUNT().replace("{n}", &props.members.with(|m| m.len()).to_string())))).variant(BadgeVariant::Outline).size(Size::Small)
                        )
                )
                .child(
                    tabs().label(copy::TD_LABEL()).tabs(split(copy::TD_TABS())).current(Prop::bind(move || tab.get()))
                        .variant(Prop::bind(move || match props.variant.get() { TeamDetailVariant::Underline => TabsVariant::Underline, TeamDetailVariant::Folder => TabsVariant::Folder }))
                        .on_change(move |i: &u32| { tab.set(*i); cx.emit(TeamDetailEvent::Tab(*i)) })
                )
                .child(
                    pane
                )
        })
    })
}
