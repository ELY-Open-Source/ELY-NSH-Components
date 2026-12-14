//! 1463 ReviewPlayer: the review cut playing with captions, and the speed to watch it at. (compose dd463052)

use ely_nsh_base::{PlaybackSpeedVariant, Size, StackVariant, VideoPlayerVariant, playback_speed, stack, video_player};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReviewPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReviewPlayerProps {
    /// The cut.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The cut's name and version.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The picture shown before it plays.
    #[prop(default)]
    pub poster: Prop<SharedString>,
    /// The caption cues.
    #[prop(default)]
    pub cues: Prop<Vec<SharedString>>,
    /// Each cue's start in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The playback rate.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// Inline or theater.
    #[prop(default)]
    pub variant: Prop<ReviewPlayerVariant>,
}

/// The looks of [`ReviewPlayer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReviewPlayerVariant {
    /// Inline.
    #[default]
    Inline,
    /// Theater.
    Theater,
}

/// What a [`ReviewPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReviewPlayerEvent {
    /// It started or paused.
    #[args(on)]
    Play(bool),
    /// The rate changed.
    #[args(rate)]
    Speed(f64),
}

/// the review cut playing with captions, and the speed to watch it at.
#[component]
pub fn ReviewPlayer(props: ReviewPlayerProps, cx: Scope<ReviewPlayerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    video_player().src(props.src).title(props.title).poster(props.poster).labels(split(copy::RP_WORDS())).cues(props.cues).times(props.times)
                        .variant(Prop::bind(move || match props.variant.get() { ReviewPlayerVariant::Inline => VideoPlayerVariant::Inline, ReviewPlayerVariant::Theater => VideoPlayerVariant::Theater }))
                        .on_play(move |v: &bool| cx.emit(ReviewPlayerEvent::Play(*v)))
                )
                .child(
                    playback_speed().label(copy::RP_SPEED()).value(props.speed).normal(copy::RP_NORMAL()).variant(PlaybackSpeedVariant::Segments).size(Size::Small).on_change(move |v: &f64| cx.emit(ReviewPlayerEvent::Speed(*v)))
                )
        })
    })
}
