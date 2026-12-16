//! 0960 ReactionsBar: quick feedback during a lesson: emoji reactions with their counts, the learner's own lit, and a pace switch to tell the teacher it is too slow, right or too fast. (compose 06b0671c)

use ely_nsh_base::{ReactionBarEvent, ReactionBarVariant, Size, StackVariant, reaction_bar, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReactionsBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReactionsBarProps {
    /// How many sent each reaction.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The reactions this learner sent.
    #[prop(default)]
    pub mine: Prop<Vec<u32>>,
    /// The pace picked: too slow, right, too fast.
    #[prop(default)]
    pub pace: Prop<u32>,
    /// Pills or a strip.
    #[prop(default)]
    pub variant: Prop<ReactionsBarVariant>,
}

/// The looks of [`ReactionsBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReactionsBarVariant {
    /// Pills.
    #[default]
    Pills,
    /// A strip.
    Strip,
}

/// What a [`ReactionsBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReactionsBarEvent {
    /// A reaction was sent or taken back.
    #[args(reaction, on)]
    React(u32, bool),
    /// The pace was set.
    #[args(pace)]
    Pace(u32),
}

/// quick feedback during a lesson: emoji reactions with their counts, the learner's own lit, and a pace switch to tell the teacher it is too slow, right or too fast.
#[component]
pub fn ReactionsBar(props: ReactionsBarProps, cx: Scope<ReactionsBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pace = signal(1u32);
            effect(move || pace.set(props.pace.get()));
            stack().variant(StackVariant::Row)
                .child(
                    reaction_bar().label(copy::RB_LABEL()).emojis(split(copy::RB_EMOJIS())).counts(props.counts).mine(props.mine).labels(split(copy::RB_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ReactionsBarVariant::Pills => ReactionBarVariant::Pills, ReactionsBarVariant::Strip => ReactionBarVariant::Strip }))
                        .on_toggle(move |e: &ReactionBarEvent| { if let ReactionBarEvent::Toggle(i, on) = e { cx.emit(ReactionsBarEvent::React(*i, *on)) } })
                )
                .child(
                    segmented_control().label(copy::RB_PACE()).items(split(copy::RB_PACES())).value(Prop::bind(move || pace.get())).size(Size::Small)
                        .on_change(move |i: &u32| { pace.set(*i); cx.emit(ReactionsBarEvent::Pace(*i)) })
                )
        })
    })
}
