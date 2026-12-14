//! 1857 ChatInputBar: the line at the foot of a chat: a reply being answered, the typing line above, the message field with attach, emoji and send keys, and a hold-to-record key. (compose 514165b9)

use ely_nsh_base::{ComposerVariant, HoldButtonVariant, Size, StackVariant, TypingIndicatorVariant, composer, hold_button, stack, typing_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChatInputBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChatInputBarProps {
    /// Shown while the field is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Who else is writing.
    #[prop(default)]
    pub typing: Prop<Vec<SharedString>>,
    /// The most characters; 0 sets no limit.
    #[prop(default)]
    pub max: Prop<u32>,
    /// A bar or a card.
    #[prop(default)]
    pub variant: Prop<ChatInputBarVariant>,
}

/// The looks of [`ChatInputBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChatInputBarVariant {
    /// A bar.
    #[default]
    Bar,
    /// A card.
    Card,
}

/// What a [`ChatInputBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChatInputBarEvent {
    /// A message was sent.
    #[args(text)]
    Send(String),
    /// The attach key was pressed.
    Attach,
    /// A voice note was recorded.
    Record,
}

/// the line at the foot of a chat: a reply being answered, the typing line above, the message field with attach, emoji and send keys, and a hold-to-record key.
#[component]
pub fn ChatInputBar(props: ChatInputBarProps, cx: Scope<ChatInputBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    typing_indicator().names(props.typing).labels(split(copy::CI_TYPING())).variant(TypingIndicatorVariant::Dots).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            composer().label(copy::CI_LABEL()).placeholder(props.placeholder).max(props.max).labels(split(copy::CI_WORDS()))
                                .variant(Prop::bind(move || match props.variant.get() { ChatInputBarVariant::Bar => ComposerVariant::Bar, ChatInputBarVariant::Card => ComposerVariant::Card }))
                                .on_send(move |v: &String| cx.emit(ChatInputBarEvent::Send(v.clone())))
                                .on_attach(move || cx.emit(ChatInputBarEvent::Attach))
                        )
                        .child(
                            hold_button().label(copy::CI_RECORD()).variant(HoldButtonVariant::Confirm).size(Size::Small).on_confirm(move || cx.emit(ChatInputBarEvent::Record))
                        )
                )
        })
    })
}
