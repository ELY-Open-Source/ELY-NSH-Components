//! 2527 ChatTranscript: a conversation with an agent: the thread's title with its message count, the messages under a day rule with your own on the right, and who is writing now. (compose 20975926)

use ely_nsh_base::{ChatThreadVariant, HeadingVariant, StackVariant, TypingIndicatorVariant, chat_thread, heading, stack, typing_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChatTranscript`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChatTranscriptProps {
    /// The conversation's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Each message's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// When each was sent.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The author whose messages are yours.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// Who is writing now.
    #[prop(default)]
    pub typing: Prop<Vec<SharedString>>,
    /// Bubbles or a log.
    #[prop(default)]
    pub variant: Prop<ChatTranscriptVariant>,
}

/// The looks of [`ChatTranscript`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChatTranscriptVariant {
    /// Message bubbles.
    #[default]
    Bubbles,
    /// Console lines.
    Log,
}

/// a conversation with an agent: the thread's title with its message count, the messages under a day rule with your own on the right, and who is writing now.
#[component]
pub fn ChatTranscript(props: ChatTranscriptProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::CR_COUNT().replace("{n}", &props.messages.with(|m| m.len()).to_string()))))
                )
                .child(
                    chat_thread().label(copy::CR_THREAD()).authors(props.authors).messages(props.messages).times(props.times).me(props.me).labels(split(copy::CR_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { ChatTranscriptVariant::Bubbles => ChatThreadVariant::Bubbles, ChatTranscriptVariant::Log => ChatThreadVariant::Log }))
                )
                .child(
                    typing_indicator().names(props.typing).labels(split(copy::CR_TYPING())).variant(TypingIndicatorVariant::Dots)
                )
        })
    })
}
