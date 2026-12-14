//! 0967 StudentSpotlight: one student's good work shown to the class: the student with their figures, the piece of work, a line from it quoted, and the class's reactions. (compose 0ca0a536)

use ely_nsh_base::{BlockquoteVariant, ImageVariant, ReactionBarEvent, ReactionBarVariant, Size, StackVariant, UserCardVariant, blockquote, image, reaction_bar, stack, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StudentSpotlight`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StudentSpotlightProps {
    /// The student.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Why they are in the spotlight.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// Their streak, points and badges.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// A picture of the work.
    #[prop(default)]
    pub work: Prop<SharedString>,
    /// A line from the work.
    #[prop(default)]
    pub quote: Prop<SharedString>,
    /// How many sent each reaction.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// Card or hover card.
    #[prop(default)]
    pub variant: Prop<StudentSpotlightVariant>,
}

/// The looks of [`StudentSpotlight`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StudentSpotlightVariant {
    /// A card.
    #[default]
    Card,
    /// A hover card.
    Hover,
}

/// What a [`StudentSpotlight`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StudentSpotlightEvent {
    /// A reaction was sent or taken back.
    #[args(reaction, on)]
    React(u32, bool),
    /// Messaging the student was asked for.
    Message,
}

/// one student's good work shown to the class: the student with their figures, the piece of work, a line from it quoted, and the class's reactions.
#[component]
pub fn StudentSpotlight(props: StudentSpotlightProps, cx: Scope<StudentSpotlightEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    user_card().name(props.name).bio(props.note).stats(split(copy::SP_STATS())).values(props.values).labels(split(copy::SP_WORDS())).presence(0)
                        .variant(Prop::bind(move || match props.variant.get() { StudentSpotlightVariant::Card => UserCardVariant::Card, StudentSpotlightVariant::Hover => UserCardVariant::Hover }))
                        .on_message(move || cx.emit(StudentSpotlightEvent::Message))
                )
                .child(
                    image().src(props.work).alt(props.quote).caption(copy::SP_WORK()).fallback(copy::SP_NO_WORK()).ratio(1.5).variant(ImageVariant::Frame)
                )
                .child(
                    blockquote().text(props.quote).cite(props.name).variant(BlockquoteVariant::Mark)
                )
                .child(
                    reaction_bar().label(copy::SP_REACTIONS()).emojis(split(copy::SP_EMOJIS())).counts(props.counts).labels(split(copy::SP_REACT_WORDS())).variant(ReactionBarVariant::Pills).size(Size::Small)
                        .on_toggle(move |e: &ReactionBarEvent| { if let ReactionBarEvent::Toggle(i, on) = e { cx.emit(StudentSpotlightEvent::React(*i, *on)) } })
                )
        })
    })
}
