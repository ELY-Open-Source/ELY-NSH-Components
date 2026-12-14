//! 1539 CameraFeed: one camera live: the picture with its name and time, a recording dot, and a key to take a snapshot. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, StatusDotVariant, VideoFrameVariant, button, stack, status_dot, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CameraFeed`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CameraFeedProps {
    /// The camera's stream or file.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The camera.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// A monitor or bare frame.
    #[prop(default)]
    pub variant: Prop<CameraFeedVariant>,
}

/// The looks of [`CameraFeed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CameraFeedVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// Bare.
    Bare,
}

/// What a [`CameraFeed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CameraFeedEvent {
    /// The feed was paused or resumed.
    #[args(paused)]
    Pause(bool),
    /// A snapshot was asked for.
    Snapshot,
}

/// one camera live: the picture with its name and time, a recording dot, and a key to take a snapshot.
#[component]
pub fn CameraFeed(props: CameraFeedProps, cx: Scope<CameraFeedEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).title(props.name).timecode(copy::CF_TIME()).live(copy::CF_LIVE()).paused(copy::CF_PAUSED()).play(copy::CF_PLAY()).pause(copy::CF_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { CameraFeedVariant::Monitor => VideoFrameVariant::Monitor, CameraFeedVariant::Bare => VideoFrameVariant::Bare }))
                        .on_pause(move |v: &bool| cx.emit(CameraFeedEvent::Pause(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            status_dot().label(copy::CF_RECORDING()).variant(StatusDotVariant::Busy).size(Size::Small)
                        )
                        .child(
                            button().label(copy::CF_SNAPSHOT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(CameraFeedEvent::Snapshot))
                        )
                )
        })
    })
}
