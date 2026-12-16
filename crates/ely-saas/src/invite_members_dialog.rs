//! 1084 InviteMembersDialog: inviting people by email with a role each, and a note of how many paid seats are left before the invites go out. (compose ffc44666)

use ely_nsh_base::{InviteDialogEvent, InviteDialogVariant, StackVariant, invite_dialog, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InviteMembersDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InviteMembersDialogProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Paid seats still free.
    #[prop(default)]
    pub seats: Prop<u32>,
    /// A dialog or inline panel.
    #[prop(default)]
    pub variant: Prop<InviteMembersDialogVariant>,
}

/// The looks of [`InviteMembersDialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InviteMembersDialogVariant {
    /// A dialog.
    #[default]
    Dialog,
    /// An inline panel.
    Inline,
}

/// What a [`InviteMembersDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InviteMembersDialogEvent {
    /// The invites were sent.
    #[args(emails, role)]
    Send(String, u32),
    /// The dialog was closed.
    Cancel,
}

/// inviting people by email with a role each, and a note of how many paid seats are left before the invites go out.
#[component]
pub fn InviteMembersDialog(props: InviteMembersDialogProps, cx: Scope<InviteMembersDialogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    invite_dialog().title(copy::IM_TITLE()).open(props.open).labels(split(copy::IM_WORDS()))
                        .body(Prop::bind(move || SharedString::from(copy::IM_BODY().replace("{n}", &props.seats.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { InviteMembersDialogVariant::Dialog => InviteDialogVariant::Dialog, InviteMembersDialogVariant::Inline => InviteDialogVariant::Inline }))
                        .on_send(move |e: &InviteDialogEvent| if let InviteDialogEvent::Send(emails, role) = e { cx.emit(InviteMembersDialogEvent::Send(emails.clone(), *role)) })
                        .on_cancel(move || cx.emit(InviteMembersDialogEvent::Cancel))
                )
        })
    })
}
