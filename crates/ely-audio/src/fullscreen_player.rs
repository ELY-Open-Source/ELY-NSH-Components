//! 1369 FullscreenPlayer: the player filling the screen: the cover at full width, the track and artist, and the player with its wave and keys. (compose 39f40aa2)

use ely_nsh_base::{AudioPlayerVariant, HeadingVariant, ImageVariant, StackVariant, audio_player, heading, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FullscreenPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FullscreenPlayerProps {
    /// The audio file or stream.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The cover picture.
    #[prop(default)]
    pub cover: Prop<SharedString>,
    /// The track.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The artist.
    #[prop(default)]
    pub artist: Prop<SharedString>,
    /// The wave, one peak per bar, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f64>>,
    /// Deck or strip player.
    #[prop(default)]
    pub variant: Prop<FullscreenPlayerVariant>,
}

/// The looks of [`FullscreenPlayer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FullscreenPlayerVariant {
    /// A deck.
    #[default]
    Deck,
    /// A strip.
    Strip,
}

/// What a [`FullscreenPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FullscreenPlayerEvent {
    /// It started or paused.
    #[args(on)]
    Play(bool),
    /// Previous was pressed.
    Previous,
    /// Next was pressed.
    Next,
}

/// the player filling the screen: the cover at full width, the track and artist, and the player with its wave and keys.
#[component]
pub fn FullscreenPlayer(props: FullscreenPlayerProps, cx: Scope<FullscreenPlayerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.cover).alt(props.title).fallback(copy::FP_NO_COVER()).ratio(1.0).variant(ImageVariant::Bleed)
                )
                .child(
                    heading().text(props.title).variant(HeadingVariant::Display)
                )
                .child(
                    audio_player().src(props.src).title(props.title).source(props.artist).peaks(props.peaks).labels(split(copy::FP_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { FullscreenPlayerVariant::Deck => AudioPlayerVariant::Deck, FullscreenPlayerVariant::Strip => AudioPlayerVariant::Strip }))
                        .on_play(move |v: &bool| cx.emit(FullscreenPlayerEvent::Play(*v)))
                        .on_previous(move || cx.emit(FullscreenPlayerEvent::Previous))
                        .on_next(move || cx.emit(FullscreenPlayerEvent::Next))
                )
        })
    })
}
