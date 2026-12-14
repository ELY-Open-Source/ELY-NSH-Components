//! 2129 PartyPanel: the party: each member's face, presence and role, the leader marked, and keys to invite someone or leave. (compose d6285785)

use ely_nsh_base::{AvatarVariant, ButtonVariant, HeadingVariant, Size, StackVariant, StatusDotVariant, TagVariant, avatar, button, heading, label, stack, status_dot, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PartyPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PartyPanelProps {
    /// The members, leader first.
    #[prop(default)]
    pub members: Prop<Vec<SharedString>>,
    /// Each member's role.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// Each member's presence: 0 online, 1 idle, 2 busy, 3 offline.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// How many the party holds.
    #[prop(default)]
    pub room: Prop<u32>,
    /// Outline or ink tags.
    #[prop(default)]
    pub variant: Prop<PartyPanelVariant>,
}

/// The looks of [`PartyPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PartyPanelVariant {
    /// Outline tags.
    #[default]
    Outline,
    /// Ink tags.
    Ink,
}

/// What a [`PartyPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PartyPanelEvent {
    /// The invite key was pressed.
    Invite,
    /// The leave key was pressed.
    Leave,
}

/// the party: each member's face, presence and role, the leader marked, and keys to invite someone or leave.
#[component]
pub fn PartyPanel(props: PartyPanelProps, cx: Scope<PartyPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.members.get().into_iter().enumerate().map(move |(i, m)| {
              let dot = match props.statuses.with(|s| s.get(i).copied().unwrap_or(0)) { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline };
              let row = stack().variant(StackVariant::Row)
                .child(avatar().name(m.clone()).variant(AvatarVariant::Round).size(Size::Small))
                .child(label().text(m).note(props.roles.with(|r| r.get(i).cloned().unwrap_or_default())))
                .child(status_dot().label(SharedString::from(ely_nsh_base::copy::parts(copy::PP_STATUS()).into_iter().nth(dot as usize).unwrap_or_default())).variant(dot).size(Size::Small));
              if i == 0 { row.child(tag().label(copy::PP_LEADER()).size(Size::Small).variant(match props.variant.get() { PartyPanelVariant::Outline => TagVariant::Outline, PartyPanelVariant::Ink => TagVariant::Ink })).into_element() } else { row.into_element() }
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::PP_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::PP_COUNT().replace("{n}", &props.members.with(|m| m.len()).to_string()).replace("{max}", &props.room.get().to_string()))))
                )
                .child(
                    rows
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::PP_INVITE()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || props.members.with(|m| m.len() as u32) >= props.room.get())).on_press(move || cx.emit(PartyPanelEvent::Invite))
                        )
                        .child(
                            button().label(copy::PP_LEAVE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(PartyPanelEvent::Leave))
                        )
                )
        })
    })
}
