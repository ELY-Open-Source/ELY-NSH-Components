//! 1544 TwoWayTalk: talking through a camera: its live picture, and keys to mute, turn the picture off and hang up. (compose 7fde77d6)

use ely_nsh_base::{CallControlsVariant, StackVariant, VideoFrameVariant, call_controls, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TwoWayTalk`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TwoWayTalkProps {
    /// The camera's stream or file.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The camera.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Docked or floating keys.
    #[prop(default)]
    pub variant: Prop<TwoWayTalkVariant>,
}

/// The looks of [`TwoWayTalk`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TwoWayTalkVariant {
    /// Docked keys.
    #[default]
    Dock,
    /// Floating keys.
    Floating,
}

/// What a [`TwoWayTalk`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TwoWayTalkEvent {
    /// The microphone was muted or opened.
    #[args(muted)]
    Mute(bool),
    /// The talk was ended.
    End,
}

/// talking through a camera: its live picture, and keys to mute, turn the picture off and hang up.
#[component]
pub fn TwoWayTalk(props: TwoWayTalkProps, cx: Scope<TwoWayTalkEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).title(props.name).timecode(copy::TT_TIME()).live(copy::TT_LIVE()).paused(copy::TT_PAUSED()).play(copy::TT_PLAY()).pause(copy::TT_PAUSE()).variant(VideoFrameVariant::Bare)
                )
                .child(
                    call_controls().label(copy::TT_LABEL()).labels(split(copy::TT_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { TwoWayTalkVariant::Dock => CallControlsVariant::Dock, TwoWayTalkVariant::Floating => CallControlsVariant::Floating }))
                        .on_mute(move |v: &bool| cx.emit(TwoWayTalkEvent::Mute(*v)))
                        .on_end(move || cx.emit(TwoWayTalkEvent::End))
                )
        })
    })
}
