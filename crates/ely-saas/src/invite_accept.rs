//! 1056 InviteAccept: an invitation to join: the workspace, who sent it and with what role, the people already there, and keys to join or decline. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, CardVariant, Size, avatar_group, button, card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InviteAccept`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InviteAcceptProps {
    /// The workspace.
    #[prop(default)]
    pub workspace: Prop<SharedString>,
    /// Who sent the invitation.
    #[prop(default)]
    pub inviter: Prop<SharedString>,
    /// The role it grants.
    #[prop(default)]
    pub role: Prop<SharedString>,
    /// The people already there.
    #[prop(default)]
    pub members: Prop<Vec<SharedString>>,
    /// Outlined, ink or railed card.
    #[prop(default)]
    pub variant: Prop<InviteAcceptVariant>,
}

/// The looks of [`InviteAccept`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InviteAcceptVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
    /// A card with a rail.
    Rail,
}

/// What a [`InviteAccept`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InviteAcceptEvent {
    /// The invitation was accepted.
    Accept,
    /// The invitation was declined.
    Decline,
}

/// an invitation to join: the workspace, who sent it and with what role, the people already there, and keys to join or decline.
#[component]
pub fn InviteAccept(props: InviteAcceptProps, cx: Scope<InviteAcceptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.workspace).meta(props.role).action(copy::IA_ACCEPT())
                .body(Prop::bind(move || SharedString::from(copy::IA_BODY().replace("{name}", &props.inviter.get()).replace("{role}", &props.role.get()))))
                .variant(Prop::bind(move || match props.variant.get() { InviteAcceptVariant::Outline => CardVariant::Outline, InviteAcceptVariant::Ink => CardVariant::Ink, InviteAcceptVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(InviteAcceptEvent::Accept))
                .child(
                    avatar_group().names(props.members).label(copy::IA_MEMBERS()).max(5).overflow(copy::IA_OVERFLOW()).more(copy::IA_MORE()).size(Size::Small)
                )
                .child(
                    button().label(copy::IA_DECLINE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(InviteAcceptEvent::Decline))
                )
        })
    })
}
