//! 1867 RepostCard: a post shared on: who reposted it and what they added, then the original post on a card of its own with a key to open it. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, CardVariant, IconGlyph, IconVariant, Size, StackVariant, TextVariant, caption, card, icon, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RepostCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RepostCardProps {
    /// Who reposted it.
    #[prop(default)]
    pub reposter: Prop<SharedString>,
    /// What they added; empty shows none.
    #[prop(default)]
    pub comment: Prop<SharedString>,
    /// Who wrote the original.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// The original post.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// When the original was posted.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// An outline or ink original.
    #[prop(default)]
    pub variant: Prop<RepostCardVariant>,
}

/// The looks of [`RepostCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RepostCardVariant {
    /// An outline original.
    #[default]
    Outline,
    /// An ink original.
    Ink,
}

/// What a [`RepostCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RepostCardEvent {
    /// The original was opened.
    Open,
}

/// a post shared on: who reposted it and what they added, then the original post on a card of its own with a key to open it.
#[component]
pub fn RepostCard(props: RepostCardProps, cx: Scope<RepostCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon().glyph(IconGlyph::Turn).variant(IconVariant::Muted).size(Size::Small)
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::RC_BY().replace("{name}", &props.reposter.get())))).variant(CaptionVariant::Note)
                        )
                )
                .child(
                    text().text(props.comment).variant(TextVariant::Body)
                )
                .child(
                    card().title(props.author).body(props.text).meta(props.time).action(copy::RC_OPEN())
                        .variant(Prop::bind(move || match props.variant.get() { RepostCardVariant::Outline => CardVariant::Outline, RepostCardVariant::Ink => CardVariant::Ink }))
                        .on_action(move || cx.emit(RepostCardEvent::Open))
                )
        })
    })
}
