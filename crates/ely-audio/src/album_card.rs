//! 1372 AlbumCard: an album as a card: the cover, the title, the artist, the year and track count, and a key to play it. (compose 39f40aa2)

use ely_nsh_base::{CardVariant, ImageVariant, card, image};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlbumCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlbumCardProps {
    /// The cover picture.
    #[prop(default)]
    pub cover: Prop<SharedString>,
    /// The album.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The artist.
    #[prop(default)]
    pub artist: Prop<SharedString>,
    /// The release year.
    #[prop(default)]
    pub year: Prop<u32>,
    /// The track count.
    #[prop(default)]
    pub tracks: Prop<u32>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<AlbumCardVariant>,
}

/// The looks of [`AlbumCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlbumCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`AlbumCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlbumCardEvent {
    /// Play was pressed.
    Play,
}

/// an album as a card: the cover, the title, the artist, the year and track count, and a key to play it.
#[component]
pub fn AlbumCard(props: AlbumCardProps, cx: Scope<AlbumCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let meta = move || SharedString::from(copy::AC_META().replace("{year}", &props.year.get().to_string()).replace("{n}", &props.tracks.get().to_string()));
            card().title(props.title).body(props.artist).meta(Prop::bind(meta)).action(copy::AC_PLAY())
                .variant(Prop::bind(move || match props.variant.get() { AlbumCardVariant::Outline => CardVariant::Outline, AlbumCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(AlbumCardEvent::Play))
                .child(
                    image().src(props.cover).alt(props.title).fallback(copy::AC_NO_COVER()).ratio(1.0).variant(ImageVariant::Plate)
                )
        })
    })
}
