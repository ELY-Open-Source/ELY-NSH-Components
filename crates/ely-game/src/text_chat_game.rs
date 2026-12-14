//! 2139 TextChatGame: chat in a match: all, team and party channels, the messages with system lines for game events, and a line to write in. (compose d6285785)

use ely_nsh_base::{ChatThreadVariant, ComposerVariant, Size, StackVariant, chat_thread, composer, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TextChatGame`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TextChatGameProps {
    /// Each message's author; empty for a game event.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The player.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// A log or bubbles.
    #[prop(default)]
    pub variant: Prop<TextChatGameVariant>,
}

/// The looks of [`TextChatGame`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextChatGameVariant {
    /// A log.
    #[default]
    Log,
    /// Bubbles.
    Bubbles,
}

/// What a [`TextChatGame`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextChatGameEvent {
    /// A message was sent to a channel.
    #[args(channel, message)]
    Send(u32, String),
}

/// chat in a match: all, team and party channels, the messages with system lines for game events, and a line to write in.
#[component]
pub fn TextChatGame(props: TextChatGameProps, cx: Scope<TextChatGameEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let channel = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TC_CHANNEL()).items(split(copy::TC_CHANNELS())).value(Prop::bind(move || channel.get())).size(Size::Small).on_change(move |i: &u32| channel.set(*i))
                )
                .child(
                    chat_thread().label(copy::TC_TITLE()).authors(props.authors).messages(props.messages).times(props.times).me(props.me).labels(split(copy::TC_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TextChatGameVariant::Log => ChatThreadVariant::Log, TextChatGameVariant::Bubbles => ChatThreadVariant::Bubbles }))
                )
                .child(
                    composer().label(copy::TC_FIELD()).placeholder(Prop::bind(move || SharedString::from(copy::TC_HINT().replace("{channel}", &ely_nsh_base::copy::part(copy::TC_CHANNELS(), channel.get() as usize))))).max(120u32).labels(split(copy::TC_KEYS())).variant(ComposerVariant::Bar)
                        .on_send(move |t: &String| { cx.emit(TextChatGameEvent::Send(channel.get_untracked(), t.clone())) })
                )
        })
    })
}
