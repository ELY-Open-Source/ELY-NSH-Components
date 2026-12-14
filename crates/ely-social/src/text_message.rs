//! 1846 TextMessage: one text message in its bubble, long ones folded to a few lines with a key to open them, and a copy key beside the time. (compose 514165b9)

use ely_nsh_base::{CopyButtonVariant, MessageBubbleVariant, Size, StackVariant, copy_button, message_bubble, stack, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TextMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TextMessageProps {
    /// The message.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Who wrote it; empty hides the line.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// When it was sent.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The delivery: 0 none, 1 sent, 2 delivered, 3 read.
    #[prop(default)]
    pub status: Prop<u32>,
    /// Theirs or yours.
    #[prop(default)]
    pub variant: Prop<TextMessageVariant>,
}

/// The looks of [`TextMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextMessageVariant {
    /// Their message.
    #[default]
    Incoming,
    /// Your message.
    Outgoing,
}

/// What a [`TextMessage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextMessageEvent {
    /// The text was copied.
    Copy,
}

/// one text message in its bubble, long ones folded to a few lines with a key to open them, and a copy key beside the time.
#[component]
pub fn TextMessage(props: TextMessageProps, cx: Scope<TextMessageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    message_bubble().author(props.author).time(props.time).statuses(split(copy::TM_STATUSES())).status(props.status)
                        .text(Prop::bind(move || props.text.with(|t| SharedString::from(t.chars().take(80).collect::<String>()))))
                        .variant(Prop::bind(move || match props.variant.get() { TextMessageVariant::Incoming => MessageBubbleVariant::Incoming, TextMessageVariant::Outgoing => MessageBubbleVariant::Outgoing }))
                )
                .child(
                    truncate().text(props.text).lines(3u32).more(copy::TM_MORE()).less(copy::TM_LESS())
                )
                .child(
                    copy_button().value(props.text).label(copy::TM_COPY()).variant(CopyButtonVariant::Quiet).size(Size::Small).on_copy(move || cx.emit(TextMessageEvent::Copy))
                )
        })
    })
}
