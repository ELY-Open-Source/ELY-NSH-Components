//! 0958 ClassChat: the class's chat: a switch between everyone and the teacher only, the messages with their times, who is typing, and a box to write and send. (compose 0ca0a536)

use ely_nsh_base::{ChatThreadVariant, ComposerVariant, Size, StackVariant, TypingIndicatorVariant, chat_thread, composer, segmented_control, stack, typing_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClassChat`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClassChatProps {
    /// Each message's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The learner's own name.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// Who is writing.
    #[prop(default)]
    pub typing: Prop<Vec<SharedString>>,
    /// Bubbles or log.
    #[prop(default)]
    pub variant: Prop<ClassChatVariant>,
}

/// The looks of [`ClassChat`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClassChatVariant {
    /// Bubbles.
    #[default]
    Bubbles,
    /// A log.
    Log,
}

/// What a [`ClassChat`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClassChatEvent {
    /// Everyone (0) or teacher only (1) was chosen.
    #[args(channel)]
    Channel(u32),
    /// A message was sent.
    #[args(text)]
    Send(String),
}

/// the class's chat: a switch between everyone and the teacher only, the messages with their times, who is typing, and a box to write and send.
#[component]
pub fn ClassChat(props: ClassChatProps, cx: Scope<ClassChatEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let channel = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CH_CHANNEL()).items(split(copy::CH_CHANNELS())).value(Prop::bind(move || channel.get())).size(Size::Small)
                        .on_change(move |i: &u32| { channel.set(*i); cx.emit(ClassChatEvent::Channel(*i)) })
                )
                .child(
                    chat_thread().label(copy::CH_LABEL()).authors(props.authors).messages(props.messages).times(props.times).me(props.me).labels(split(copy::CH_THREAD())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ClassChatVariant::Bubbles => ChatThreadVariant::Bubbles, ClassChatVariant::Log => ChatThreadVariant::Log }))
                )
                .child(
                    typing_indicator().names(props.typing).labels(split(copy::CH_TYPING())).variant(TypingIndicatorVariant::Dots).size(Size::Small)
                )
                .child(
                    composer().label(Prop::bind(move || SharedString::from(if channel.get() == 0 { copy::CH_TO_ALL() } else { copy::CH_TO_TEACHER() }))).placeholder(copy::CH_PLACEHOLDER()).max(500).labels(split(copy::CH_COMPOSER())).variant(ComposerVariant::Bar)
                        .on_send(move |t: &String| cx.emit(ClassChatEvent::Send(t.clone())))
                )
        })
    })
}
