//! 0873 CareTeamPanel: the people caring for a patient: their faces with who is in, each with their role, and a key to message the whole team. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, PanelVariant, PresenceAvatarsVariant, Size, button, list, panel, presence_avatars};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CareTeamPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CareTeamPanelProps {
    /// The team members.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's role.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// Each one's status: 0 in, 1 away, 2 busy, 3 off.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// A stack or roster of faces.
    #[prop(default)]
    pub variant: Prop<CareTeamPanelVariant>,
}

/// The looks of [`CareTeamPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CareTeamPanelVariant {
    /// A stack.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`CareTeamPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CareTeamPanelEvent {
    /// A member was opened.
    #[args(member)]
    Open(u32),
    /// Messaging the team was asked for.
    Message,
}

/// the people caring for a patient: their faces with who is in, each with their role, and a key to message the whole team.
#[component]
pub fn CareTeamPanel(props: CareTeamPanelProps, cx: Scope<CareTeamPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::CT_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    presence_avatars().label(copy::CT_FACES()).names(props.names).statuses(props.statuses).labels(split(copy::CT_WORDS())).max(6)
                        .variant(Prop::bind(move || match props.variant.get() { CareTeamPanelVariant::Stack => PresenceAvatarsVariant::Stack, CareTeamPanelVariant::Roster => PresenceAvatarsVariant::Roster }))
                        .on_select(move |i: &u32| cx.emit(CareTeamPanelEvent::Open(*i)))
                )
                .child(
                    list().label(copy::CT_ROLES()).items(props.names).descriptions(props.roles).empty(copy::CT_EMPTY()).size(Size::Small).on_select(move |i: &u32| cx.emit(CareTeamPanelEvent::Open(*i)))
                )
                .child(
                    button().label(copy::CT_MESSAGE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(CareTeamPanelEvent::Message))
                )
        })
    })
}
