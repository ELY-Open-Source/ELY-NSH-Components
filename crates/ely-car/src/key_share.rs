//! 1715 KeyShare: lending the car: addresses to send a key to, the access it gives, and a send key that counts them. (compose eaaaed5c)

use ely_nsh_base::{InviteDialogEvent, InviteDialogVariant, invite_dialog};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KeyShare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KeyShareProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// A dialog or inline.
    #[prop(default)]
    pub variant: Prop<KeyShareVariant>,
}

/// The looks of [`KeyShare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KeyShareVariant {
    /// A dialog.
    #[default]
    Dialog,
    /// Inline.
    Inline,
}

/// What a [`KeyShare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyShareEvent {
    /// Send was pressed.
    #[args(emails, access)]
    Send(String, u32),
    /// Cancel was pressed.
    Cancel,
}

/// lending the car: addresses to send a key to, the access it gives, and a send key that counts them.
#[component]
pub fn KeyShare(props: KeyShareProps, cx: Scope<KeyShareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            invite_dialog().title(copy::KS_TITLE()).body(copy::KS_BODY()).open(props.open).labels(split(copy::KS_WORDS()))
                .variant(Prop::bind(move || match props.variant.get() { KeyShareVariant::Dialog => InviteDialogVariant::Dialog, KeyShareVariant::Inline => InviteDialogVariant::Inline }))
                .on_send(move |e: &InviteDialogEvent| { if let InviteDialogEvent::Send(m, a) = e { cx.emit(KeyShareEvent::Send(m.clone(), *a)) } })
                .on_cancel(move || cx.emit(KeyShareEvent::Cancel))
        })
    })
}
