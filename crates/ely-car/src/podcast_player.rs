//! 1657 PodcastPlayer: an episode on a deck with its waveform and transport, and the speed to play it at. (compose eaaaed5c)

use ely_nsh_base::{AudioPlayerVariant, Size, StackVariant, audio_player, playback_speed, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PodcastPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PodcastPlayerProps {
    /// The episode file or stream.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The episode.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The show.
    #[prop(default)]
    pub show: Prop<SharedString>,
    /// The waveform, 0 to 1 per bar.
    #[prop(default)]
    pub peaks: Prop<Vec<f64>>,
    /// The speed, 1 normal.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// A deck or strip.
    #[prop(default)]
    pub variant: Prop<PodcastPlayerVariant>,
}

/// The looks of [`PodcastPlayer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PodcastPlayerVariant {
    /// A deck.
    #[default]
    Deck,
    /// A strip.
    Strip,
}

/// What a [`PodcastPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PodcastPlayerEvent {
    /// Play or pause was pressed.
    #[args(playing)]
    Play(bool),
    /// The speed changed.
    #[args(speed)]
    Speed(f64),
}

/// an episode on a deck with its waveform and transport, and the speed to play it at.
#[component]
pub fn PodcastPlayer(props: PodcastPlayerProps, cx: Scope<PodcastPlayerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    audio_player().src(props.src).title(props.title).source(props.show).peaks(props.peaks).labels(split(copy::PD_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { PodcastPlayerVariant::Deck => AudioPlayerVariant::Deck, PodcastPlayerVariant::Strip => AudioPlayerVariant::Strip }))
                        .on_play(move |p: &bool| cx.emit(PodcastPlayerEvent::Play(*p)))
                )
                .child(
                    playback_speed().label(copy::PD_SPEED()).value(props.speed).normal(copy::PD_NORMAL()).size(Size::Small).on_change(move |v: &f64| cx.emit(PodcastPlayerEvent::Speed(*v)))
                )
        })
    })
}
