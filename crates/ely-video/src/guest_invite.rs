//! 1496 GuestInvite: inviting a guest onto the stream: the invite form with their role, and the join link as a code to scan or copy. (compose dd463052)

use ely_nsh_base::{CopyButtonVariant, InviteDialogEvent, InviteDialogVariant, Size, StackVariant, copy_button, invite_dialog, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GuestInvite`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GuestInviteProps {
    /// The join link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// Inline or a dialog.
    #[prop(default)]
    pub variant: Prop<GuestInviteVariant>,
}

/// The looks of [`GuestInvite`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GuestInviteVariant {
    /// Inline.
    #[default]
    Inline,
    /// A dialog.
    Dialog,
}

/// What a [`GuestInvite`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GuestInviteEvent {
    /// The invites went out.
    #[args(emails, role)]
    Send(String, u32),
    /// The invite was closed.
    Cancel,
}

/// inviting a guest onto the stream: the invite form with their role, and the join link as a code to scan or copy.
#[component]
pub fn GuestInvite(props: GuestInviteProps, cx: Scope<GuestInviteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    invite_dialog().title(copy::GI_TITLE()).body(copy::GI_BODY()).open(true).labels(split(copy::GI_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { GuestInviteVariant::Inline => InviteDialogVariant::Inline, GuestInviteVariant::Dialog => InviteDialogVariant::Dialog }))
                        .on_send(move |e: &InviteDialogEvent| if let InviteDialogEvent::Send(m, r) = e { cx.emit(GuestInviteEvent::Send(m.clone(), *r)) })
                        .on_cancel(move || cx.emit(GuestInviteEvent::Cancel))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            qr_code().value(props.link).label(copy::GI_CODE()).caption(copy::GI_SCAN()).size(Size::Small)
                        )
                        .child(
                            copy_button().value(props.link).label(copy::GI_COPY()).variant(CopyButtonVariant::Outline).size(Size::Small)
                        )
                )
        })
    })
}
