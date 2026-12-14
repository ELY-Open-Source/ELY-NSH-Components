//! 2027 CollabInvite: asking others to work on a video: who is on it already with their role, and an invite key opening addresses, a role for them and send. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, InviteDialogEvent, InviteDialogVariant, Size, StackVariant, button, description_list, invite_dialog, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CollabInvite`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CollabInviteProps {
    /// Who is on it.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's role.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// A dialog or inline.
    #[prop(default)]
    pub variant: Prop<CollabInviteVariant>,
}

/// The looks of [`CollabInvite`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CollabInviteVariant {
    /// A dialog.
    #[default]
    Dialog,
    /// Inline.
    Inline,
}

/// What a [`CollabInvite`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollabInviteEvent {
    /// Invites were sent.
    #[args(addresses, role)]
    Send(String, u32),
}

/// asking others to work on a video: who is on it already with their role, and an invite key opening addresses, a role for them and send.
#[component]
pub fn CollabInvite(props: CollabInviteProps, cx: Scope<CollabInviteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let open = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::CI_TEAM()).terms(props.names).details(props.roles).variant(DescriptionListVariant::Rows)
                )
                .child(
                    button().label(copy::CI_INVITE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || open.set(true))
                )
                .child(
                    invite_dialog().title(copy::CI_TITLE()).body(copy::CI_BODY()).open(Prop::bind(move || open.get())).labels(split(copy::CI_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { CollabInviteVariant::Dialog => InviteDialogVariant::Dialog, CollabInviteVariant::Inline => InviteDialogVariant::Inline }))
                        .on_send(move |e: &InviteDialogEvent| if let InviteDialogEvent::Send(a, r) = e { open.set(false); cx.emit(CollabInviteEvent::Send(a.clone(), *r)) })
                        .on_cancel(move || open.set(false))
                )
        })
    })
}
