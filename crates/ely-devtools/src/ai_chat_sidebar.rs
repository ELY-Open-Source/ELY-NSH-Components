//! 1270 AiChatSidebar: an AI assistant beside the code: the conversation, chips for the files to share as context, and a box to write and send. (compose 82517136)

use ely_nsh_base::{ChatThreadVariant, ChipSelectVariant, ComposerVariant, HeadingVariant, Size, StackVariant, chat_thread, chip_select, composer, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AiChatSidebar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AiChatSidebarProps {
    /// Each message's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The author who is the user.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// The files that may go along as context.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Bubbles or a log.
    #[prop(default)]
    pub variant: Prop<AiChatSidebarVariant>,
}

/// The looks of [`AiChatSidebar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AiChatSidebarVariant {
    /// Bubbles.
    #[default]
    Bubbles,
    /// A log.
    Log,
}

/// What a [`AiChatSidebar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AiChatSidebarEvent {
    /// A message was sent with the files picked.
    #[args(message, files)]
    Send(String, Vec<String>),
}

/// an AI assistant beside the code: the conversation, chips for the files to share as context, and a box to write and send.
#[component]
pub fn AiChatSidebar(props: AiChatSidebarProps, cx: Scope<AiChatSidebarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<String>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::AS_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    chat_thread().label(copy::AS_LABEL()).authors(props.authors).messages(props.messages).times(props.times).me(props.me).labels(split(copy::AS_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AiChatSidebarVariant::Bubbles => ChatThreadVariant::Bubbles, AiChatSidebarVariant::Log => ChatThreadVariant::Log }))
                )
                .child(
                    chip_select().label(copy::AS_CONTEXT()).items(props.files).variant(ChipSelectVariant::Outline).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    composer().label(copy::AS_ASK()).placeholder(copy::AS_ASK_HINT()).max(4000).labels(split(copy::AS_COMPOSER_WORDS())).variant(ComposerVariant::Bar)
                        .on_send(move |m: &String| cx.emit(AiChatSidebarEvent::Send(m.clone(), picked.get())))
                )
        })
    })
}
