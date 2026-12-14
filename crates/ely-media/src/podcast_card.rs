//! 1995 PodcastCard: a show on a card: its square art, the host, a description folded to three lines, its category and episode count, and a follow key. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CaptionVariant, CardVariant, ImageVariant, Size, StackVariant, TagVariant, button, caption, card, image, stack, tag, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PodcastCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PodcastCardProps {
    /// The show's art.
    #[prop(default)]
    pub art: Prop<SharedString>,
    /// The show.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Who hosts it.
    #[prop(default)]
    pub host: Prop<SharedString>,
    /// What it is about.
    #[prop(default)]
    pub about: Prop<SharedString>,
    /// Its category.
    #[prop(default)]
    pub category: Prop<SharedString>,
    /// How many episodes it has.
    #[prop(default)]
    pub episodes: Prop<u32>,
    /// An outline, ink or rail card.
    #[prop(default)]
    pub variant: Prop<PodcastCardVariant>,
}

/// The looks of [`PodcastCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PodcastCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
    /// A rail card.
    Rail,
}

/// What a [`PodcastCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PodcastCardEvent {
    /// The show was opened.
    Open,
    /// The follow key was pressed.
    Follow,
}

/// a show on a card: its square art, the host, a description folded to three lines, its category and episode count, and a follow key.
#[component]
pub fn PodcastCard(props: PodcastCardProps, cx: Scope<PodcastCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.title).meta(props.host).action(copy::PC_OPEN())
                .variant(Prop::bind(move || match props.variant.get() { PodcastCardVariant::Outline => CardVariant::Outline, PodcastCardVariant::Ink => CardVariant::Ink, PodcastCardVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(PodcastCardEvent::Open))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            image().src(props.art).alt(props.title).fallback(copy::PC_MISSING()).ratio(1.0).variant(ImageVariant::Plate)
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    truncate().text(props.about).lines(3u32).more(copy::PC_MORE()).less(copy::PC_LESS())
                                )
                                .child(
                                    stack().variant(StackVariant::Row)
                                        .child(
                                            tag().label(props.category).variant(TagVariant::Outline).size(Size::Small)
                                        )
                                        .child(
                                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::PC_EPISODES().replace("{n}", &props.episodes.get().to_string()))))
                                        )
                                )
                                .child(
                                    button().label(copy::PC_FOLLOW()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(PodcastCardEvent::Follow))
                                )
                        )
                )
        })
    })
}
