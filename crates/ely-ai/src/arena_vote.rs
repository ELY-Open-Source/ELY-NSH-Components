//! 2601 ArenaVote: a blind vote between two models: the prompt, two unnamed answers, keys to vote, and after the vote the models named. (compose 20975926)

use ely_nsh_base::{ButtonGroupVariant, MessageBubbleVariant, StackVariant, button_group, message_bubble, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArenaVote`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArenaVoteProps {
    /// The prompt.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// Answers A and B.
    #[prop(default)]
    pub answers: Prop<Vec<SharedString>>,
    /// The models behind A and B.
    #[prop(default)]
    pub models: Prop<Vec<SharedString>>,
    /// Outline or primary keys.
    #[prop(default)]
    pub variant: Prop<ArenaVoteVariant>,
}

/// The looks of [`ArenaVote`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArenaVoteVariant {
    /// Outline.
    #[default]
    Outline,
    /// Primary.
    Primary,
}

/// What a [`ArenaVote`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArenaVoteEvent {
    /// A vote was cast: A, tie, B or both bad.
    #[args(vote)]
    Vote(u32),
}

/// a blind vote between two models: the prompt, two unnamed answers, keys to vote, and after the vote the models named.
#[component]
pub fn ArenaVote(props: ArenaVoteProps, cx: Scope<ArenaVoteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let voted = signal(false);
            let side = move |i: usize| if voted.get() { props.models.with(|m| m.get(i).cloned().unwrap_or_default()) } else { split(copy::AV_SIDES()).get(i).cloned().unwrap_or_default() };
            stack().variant(StackVariant::Column)
                .child(
                    message_bubble().text(props.prompt).author(copy::AV_YOU()).variant(MessageBubbleVariant::Outgoing)
                )
                .child(
                    message_bubble().author(Prop::bind(move || side(0))).text(Prop::bind(move || props.answers.with(|a| a.first().cloned().unwrap_or_default()))).variant(MessageBubbleVariant::Incoming)
                )
                .child(
                    message_bubble().author(Prop::bind(move || side(1))).text(Prop::bind(move || props.answers.with(|a| a.get(1).cloned().unwrap_or_default()))).variant(MessageBubbleVariant::Incoming)
                )
                .child(
                    button_group().label(copy::AV_VOTE()).items(split(copy::AV_VOTES())).disabled(Prop::bind(move || voted.get()))
                        .variant(Prop::bind(move || match props.variant.get() { ArenaVoteVariant::Outline => ButtonGroupVariant::Outline, ArenaVoteVariant::Primary => ButtonGroupVariant::Primary }))
                        .on_press(move |i: &u32| { voted.set(true); cx.emit(ArenaVoteEvent::Vote(*i)) })
                )
        })
    })
}
