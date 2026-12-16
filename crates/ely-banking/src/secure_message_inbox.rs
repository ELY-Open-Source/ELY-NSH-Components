//! 0584 SecureMessageInbox: messages with the bank: threads with their last line, time and unread count, pinned ones first, a new message one key away. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, ConversationListVariant, StackVariant, button, conversation_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SecureMessageInbox`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SecureMessageInboxProps {
    /// Each thread's subject.
    #[prop(default)]
    pub subjects: Prop<Vec<SharedString>>,
    /// Each thread's last message.
    #[prop(default)]
    pub previews: Prop<Vec<SharedString>>,
    /// Each thread's last time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each thread's unread count.
    #[prop(default)]
    pub unread: Prop<Vec<u32>>,
    /// Each thread's marks: 1 pinned, 2 muted, 3 both.
    #[prop(default)]
    pub marks: Prop<Vec<u32>>,
    /// Roomy or dense rows.
    #[prop(default)]
    pub variant: Prop<SecureMessageInboxVariant>,
}

/// The looks of [`SecureMessageInbox`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SecureMessageInboxVariant {
    /// Roomy rows.
    #[default]
    Rows,
    /// Dense rows.
    Dense,
}

/// What a [`SecureMessageInbox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SecureMessageInboxEvent {
    /// A thread was opened.
    #[args(index)]
    Open(u32),
    /// A new message was asked for.
    Compose,
}

/// messages with the bank: threads with their last line, time and unread count, pinned ones first, a new message one key away.
#[component]
pub fn SecureMessageInbox(props: SecureMessageInboxProps, cx: Scope<SecureMessageInboxEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    conversation_list().label(copy::SM_LABEL()).names(props.subjects).previews(props.previews).times(props.times).unread(props.unread).marks(props.marks).labels(split(copy::SM_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { SecureMessageInboxVariant::Rows => ConversationListVariant::Rows, SecureMessageInboxVariant::Dense => ConversationListVariant::Dense }))
                        .on_select(move |i: &u32| cx.emit(SecureMessageInboxEvent::Open(*i)))
                )
                .child(
                    button().label(copy::SM_COMPOSE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SecureMessageInboxEvent::Compose))
                )
        })
    })
}
