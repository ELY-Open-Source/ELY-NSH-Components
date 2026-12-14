//! 1839 TripCollaborators: who plans the trip together: each person with a status square, and the invite to add more by address with a role. (compose f117ead0)

use ely_nsh_base::{InviteDialogEvent, InviteDialogVariant, PresenceAvatarsVariant, StackVariant, invite_dialog, presence_avatars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TripCollaborators`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TripCollaboratorsProps {
    /// The people.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's status: 0 online, 1 away, 2 busy, 3 offline.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// The invite is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// A dialog or inline invite.
    #[prop(default)]
    pub variant: Prop<TripCollaboratorsVariant>,
}

/// The looks of [`TripCollaborators`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TripCollaboratorsVariant {
    /// A dialog.
    #[default]
    Dialog,
    /// Inline.
    Inline,
}

/// What a [`TripCollaborators`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TripCollaboratorsEvent {
    /// Invites were sent with the role.
    #[args(role)]
    Invite(u32),
    /// The invite was cancelled.
    Cancel,
}

/// who plans the trip together: each person with a status square, and the invite to add more by address with a role.
#[component]
pub fn TripCollaborators(props: TripCollaboratorsProps, cx: Scope<TripCollaboratorsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    presence_avatars().label(copy::CO_PEOPLE()).names(props.names).statuses(props.statuses).labels(split(copy::CO_WORDS())).max(6u32).variant(PresenceAvatarsVariant::Roster)
                )
                .child(
                    invite_dialog().title(copy::CO_TITLE()).body(copy::CO_BODY()).open(props.open).labels(split(copy::CO_INVITE()))
                        .variant(Prop::bind(move || match props.variant.get() { TripCollaboratorsVariant::Dialog => InviteDialogVariant::Dialog, TripCollaboratorsVariant::Inline => InviteDialogVariant::Inline }))
                        .on_send(move |e: &InviteDialogEvent| { if let InviteDialogEvent::Send(_, r) = e { cx.emit(TripCollaboratorsEvent::Invite(*r)) } }).on_cancel(move || cx.emit(TripCollaboratorsEvent::Cancel))
                )
        })
    })
}
