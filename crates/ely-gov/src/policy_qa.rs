//! 2427 PolicyQa: asking about a policy: the questions and answers so far, suggested questions to ask in one press, and a box to ask another. (compose 13cd6e1b)

use ely_nsh_base::{ButtonGroupVariant, ChatThreadVariant, ComposerVariant, Size, StackVariant, button_group, chat_thread, composer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PolicyQa`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PolicyQaProps {
    /// Who wrote each message.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The asker's name.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// Questions to ask in one press.
    #[prop(default)]
    pub suggestions: Prop<Vec<SharedString>>,
    /// Bubbles or a log.
    #[prop(default)]
    pub variant: Prop<PolicyQaVariant>,
}

/// The looks of [`PolicyQa`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PolicyQaVariant {
    /// Bubbles.
    #[default]
    Bubbles,
    /// A log.
    Log,
}

/// What a [`PolicyQa`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PolicyQaEvent {
    /// A question was asked.
    #[args(question)]
    Ask(String),
}

/// asking about a policy: the questions and answers so far, suggested questions to ask in one press, and a box to ask another.
#[component]
pub fn PolicyQa(props: PolicyQaProps, cx: Scope<PolicyQaEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    chat_thread().label(copy::PQ_THREAD()).authors(props.authors).messages(props.messages).times(props.times).me(props.me).labels(split(copy::PQ_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PolicyQaVariant::Bubbles => ChatThreadVariant::Bubbles, PolicyQaVariant::Log => ChatThreadVariant::Log }))
                )
                .child(
                    button_group().label(copy::PQ_TRY()).items(props.suggestions).variant(ButtonGroupVariant::Outline).size(Size::Small)
                        .on_press(move |i: &u32| if let Some(q) = props.suggestions.with(|s| s.get(*i as usize).cloned()) { cx.emit(PolicyQaEvent::Ask(q.to_string())) })
                )
                .child(
                    composer().label(copy::PQ_ASK()).placeholder(copy::PQ_HINT()).max(300).labels(split(copy::PQ_KEYS())).variant(ComposerVariant::Bar)
                        .on_send(move |v: &String| cx.emit(PolicyQaEvent::Ask(v.clone())))
                )
        })
    })
}
