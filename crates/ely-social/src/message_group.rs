//! 1845 MessageGroup: a run of messages from one person: their avatar on a rail, their name and the first time, then each message, the last with its delivery mark. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, MessageBubbleVariant, Size, StackVariant, avatar, label, message_bubble, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MessageGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MessageGroupProps {
    /// Who wrote them.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// When the run began.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The last message's delivery: 0 none, 1 sent, 2 delivered, 3 read.
    #[prop(default)]
    pub status: Prop<u32>,
    /// Theirs or yours.
    #[prop(default)]
    pub variant: Prop<MessageGroupVariant>,
}

/// The looks of [`MessageGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MessageGroupVariant {
    /// Their messages.
    #[default]
    Incoming,
    /// Your messages.
    Outgoing,
}

/// a run of messages from one person: their avatar on a rail, their name and the first time, then each message, the last with its delivery mark.
#[component]
pub fn MessageGroup(props: MessageGroupProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look = move || match props.variant.get() { MessageGroupVariant::Incoming => MessageBubbleVariant::Incoming, MessageGroupVariant::Outgoing => MessageBubbleVariant::Outgoing };
            let runs = dynamic(move || { let n = props.messages.with(|m| m.len()); stack().variant(StackVariant::Column).children(props.messages.get().into_iter().enumerate().map(move |(i, m)|
                message_bubble().text(m).statuses(split(copy::MG_STATUSES())).status(if i + 1 == n { props.status.get() } else { 0 }).variant(look()).size(Size::Default))).into_element() });
            stack().variant(StackVariant::Row)
                .child(
                    avatar().name(props.author).src(props.src).variant(AvatarVariant::Round).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            label().text(props.author).note(props.time)
                        )
                        .child(
                            runs
                        )
                )
        })
    })
}
