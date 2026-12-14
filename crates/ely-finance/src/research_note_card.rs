//! 0436 ResearchNoteCard: an analyst's note: rating and target on badges, the thesis quoted and folded, tagged topics, the full report one press away. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, BlockquoteVariant, CardVariant, Size, StackVariant, TagVariant, badge, blockquote, card, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ResearchNoteCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResearchNoteCardProps {
    /// The note's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Analyst and date.
    #[prop(default)]
    pub byline: Prop<SharedString>,
    /// The rating, as the house writes it.
    #[prop(default)]
    pub rating: Prop<SharedString>,
    /// The price target.
    #[prop(default)]
    pub target: Prop<SharedString>,
    /// The thesis.
    #[prop(default)]
    pub thesis: Prop<SharedString>,
    /// Topic tags.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<ResearchNoteCardVariant>,
}

/// The looks of [`ResearchNoteCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResearchNoteCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An inverted card.
    Ink,
}

/// What a [`ResearchNoteCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResearchNoteCardEvent {
    /// The full report was asked for.
    Read,
}

/// an analyst's note: rating and target on badges, the thesis quoted and folded, tagged topics, the full report one press away.
#[component]
pub fn ResearchNoteCard(props: ResearchNoteCardProps, cx: Scope<ResearchNoteCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tags = dynamic(move || props.topics.get().into_iter().map(|t| tag().label(t).variant(TagVariant::Outline).size(Size::Small)).collect::<Vec<_>>());
            card().title(props.title).meta(props.byline).action(copy::RN_READ())
                .variant(Prop::bind(move || match props.variant.get() { ResearchNoteCardVariant::Outline => CardVariant::Outline, ResearchNoteCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(ResearchNoteCardEvent::Read))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(props.rating).variant(BadgeVariant::Accent)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(copy::RN_TARGET().replace("{price}", &props.target.get())))).variant(BadgeVariant::Outline)
                        )
                )
                .child(
                    blockquote().text(props.thesis).cite(props.byline).variant(BlockquoteVariant::Rail)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(tags)
                )
        })
    })
}
