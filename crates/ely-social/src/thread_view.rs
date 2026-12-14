//! 1905 ThreadView: a thread opened from a message: the first message on its own, the reply count on a rule, the replies, and a reply line. (compose 514165b9)

use ely_nsh_base::{ChatThreadVariant, DividerVariant, HeadingVariant, IconButtonVariant, IconGlyph, MentionInputVariant, MessageBubbleVariant, Size, StackVariant, chat_thread, divider, heading, icon_button, mention_input, message_bubble, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ThreadView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ThreadViewProps {
    /// Who started the thread.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// The first message.
    #[prop(default)]
    pub root: Prop<SharedString>,
    /// Each reply's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The replies, oldest first.
    #[prop(default)]
    pub replies: Prop<Vec<SharedString>>,
    /// Each reply's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Whose replies are this side's own.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// Bubbles or a log.
    #[prop(default)]
    pub variant: Prop<ThreadViewVariant>,
}

/// The looks of [`ThreadView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ThreadViewVariant {
    /// Bubbles.
    #[default]
    Bubbles,
    /// A log.
    Log,
}

/// What a [`ThreadView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ThreadViewEvent {
    /// A reply was sent.
    #[args(text)]
    Reply(String),
    /// The thread closed.
    Close,
}

/// a thread opened from a message: the first message on its own, the reply count on a rule, the replies, and a reply line.
#[component]
pub fn ThreadView(props: ThreadViewProps, cx: Scope<ThreadViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::TV_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Close).label(copy::TV_CLOSE()).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || cx.emit(ThreadViewEvent::Close))
                        )
                )
                .child(
                    message_bubble().text(props.root).author(props.author).variant(MessageBubbleVariant::Incoming)
                )
                .child(
                    divider().variant(DividerVariant::Rule).label(Prop::bind(move || SharedString::from(copy::TV_COUNT().replace("{n}", &props.replies.with(|r| r.len()).to_string()))))
                )
                .child(
                    chat_thread().label(copy::TV_LABEL()).authors(props.authors).messages(props.replies).times(props.times).me(props.me).labels(split(copy::TV_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ThreadViewVariant::Bubbles => ChatThreadVariant::Bubbles, ThreadViewVariant::Log => ChatThreadVariant::Log }))
                )
                .child(
                    mention_input().label(copy::TV_REPLY()).placeholder(copy::TV_REPLY_HINT()).people(props.authors).labels(split(copy::TV_MENTION())).variant(MentionInputVariant::Composer)
                        .on_submit(move |v: &String| cx.emit(ThreadViewEvent::Reply(v.clone())))
                )
        })
    })
}
