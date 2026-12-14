//! 1554 ClipPlayback: a recorded clip: the player with its notes on the rail, when it was taken, and a key to save it. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, CaptionVariant, Size, StackVariant, VideoPlayerVariant, button, caption, stack, video_player};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClipPlayback`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClipPlaybackProps {
    /// The clip.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The camera and event.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When it was recorded.
    #[prop(default)]
    pub taken: Prop<SharedString>,
    /// The notes on the clip.
    #[prop(default)]
    pub cues: Prop<Vec<SharedString>>,
    /// Each note's start, in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// Inline or theater player.
    #[prop(default)]
    pub variant: Prop<ClipPlaybackVariant>,
}

/// The looks of [`ClipPlayback`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClipPlaybackVariant {
    /// Inline.
    #[default]
    Inline,
    /// Theater.
    Theater,
}

/// What a [`ClipPlayback`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClipPlaybackEvent {
    /// The clip played or paused.
    #[args(playing)]
    Play(bool),
    /// Save was pressed.
    Save,
}

/// a recorded clip: the player with its notes on the rail, when it was taken, and a key to save it.
#[component]
pub fn ClipPlayback(props: ClipPlaybackProps, cx: Scope<ClipPlaybackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    video_player().src(props.src).title(props.title).labels(split(copy::CP_WORDS())).cues(props.cues).times(props.times)
                        .variant(Prop::bind(move || match props.variant.get() { ClipPlaybackVariant::Inline => VideoPlayerVariant::Inline, ClipPlaybackVariant::Theater => VideoPlayerVariant::Theater }))
                        .on_play(move |v: &bool| cx.emit(ClipPlaybackEvent::Play(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            caption().text(props.taken).variant(CaptionVariant::Note)
                        )
                        .child(
                            button().label(copy::CP_SAVE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ClipPlaybackEvent::Save))
                        )
                )
        })
    })
}
