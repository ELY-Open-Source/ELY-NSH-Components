//! 0934 LessonPlayer: a video lesson: the player with its captions, a speed control under it, the transcript that follows the playhead, and a key that marks the lesson done. (compose 0ca0a536)

use ely_nsh_base::{PlaybackSpeedVariant, Size, StackVariant, SubtitleTrackVariant, ToggleButtonVariant, VideoPlayerVariant, playback_speed, stack, subtitle_track, toggle_button, video_player};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LessonPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LessonPlayerProps {
    /// The lesson video.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The lesson title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The transcript lines.
    #[prop(default)]
    pub cues: Prop<Vec<SharedString>>,
    /// Each line's start, in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// Inline or theater player.
    #[prop(default)]
    pub variant: Prop<LessonPlayerVariant>,
}

/// The looks of [`LessonPlayer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LessonPlayerVariant {
    /// Inline.
    #[default]
    Inline,
    /// Theater.
    Theater,
}

/// What a [`LessonPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LessonPlayerEvent {
    /// The speed changed.
    #[args(rate)]
    Speed(f64),
    /// The lesson was marked done.
    Done,
}

/// a video lesson: the player with its captions, a speed control under it, the transcript that follows the playhead, and a key that marks the lesson done.
#[component]
pub fn LessonPlayer(props: LessonPlayerProps, cx: Scope<LessonPlayerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rate = signal(1.0f64);
            let done = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    video_player().src(props.src).title(props.title).labels(split(copy::LP_PLAYER())).cues(props.cues).times(props.times)
                        .variant(Prop::bind(move || match props.variant.get() { LessonPlayerVariant::Inline => VideoPlayerVariant::Inline, LessonPlayerVariant::Theater => VideoPlayerVariant::Theater }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            playback_speed().label(copy::LP_SPEED()).value(Prop::bind(move || rate.get())).normal(copy::LP_NORMAL()).variant(PlaybackSpeedVariant::Segments).size(Size::Small)
                                .on_change(move |v: &f64| { rate.set(*v); cx.emit(LessonPlayerEvent::Speed(*v)) })
                        )
                        .child(
                            toggle_button().label(copy::LP_DONE()).pressed(Prop::bind(move || done.get())).variant(ToggleButtonVariant::Accent).size(Size::Small)
                                .on_change(move |v: &bool| { done.set(*v); if *v { cx.emit(LessonPlayerEvent::Done) } })
                        )
                )
                .child(
                    subtitle_track().label(copy::LP_TRANSCRIPT()).off(copy::LP_OFF()).tracks(split(copy::LP_TRACKS())).cues(props.cues).times(props.times).value(1).variant(SubtitleTrackVariant::Transcript)
                )
        })
    })
}
