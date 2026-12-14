//! 1925 VideoToggle: the camera key beside your own picture: the camera crossed out when off and the preview stood down to a paused tag. (compose 514165b9)

use ely_nsh_base::{IconButtonVariant, IconGlyph, StackVariant, VideoFrameVariant, icon_button, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VideoToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VideoToggleProps {
    /// The camera is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Your camera's stream.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// A monitor or bare preview.
    #[prop(default)]
    pub variant: Prop<VideoToggleVariant>,
}

/// The looks of [`VideoToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VideoToggleVariant {
    /// A monitor preview.
    #[default]
    Monitor,
    /// A bare preview.
    Bare,
}

/// What a [`VideoToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoToggleEvent {
    /// The camera was turned on or off.
    #[args(on)]
    Change(bool),
}

/// the camera key beside your own picture: the camera crossed out when off and the preview stood down to a paused tag.
#[component]
pub fn VideoToggle(props: VideoToggleProps, cx: Scope<VideoToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.checked.get_untracked());
            effect(move || on.set(props.checked.get()));
            stack().variant(StackVariant::Row)
                .child(
                    icon_button().variant(IconButtonVariant::Outline)
                        .glyph(Prop::bind(move || if on.get() { IconGlyph::Camera } else { IconGlyph::CameraOff }))
                        .label(Prop::bind(move || SharedString::from(if on.get() { copy::VT_OFF() } else { copy::VT_ON() })))
                        .on_press(move || { on.update(|o| *o = !*o); cx.emit(VideoToggleEvent::Change(on.get_untracked())) })
                )
                .child(
                    video_frame().title(copy::VT_YOU()).timecode(copy::VT_TIME()).live(copy::VT_LIVE()).paused(copy::VT_PAUSED()).play(copy::VT_PLAY()).pause(copy::VT_PAUSE())
                        .src(Prop::bind(move || if on.get() { props.src.get() } else { SharedString::default() }))
                        .variant(Prop::bind(move || match props.variant.get() { VideoToggleVariant::Monitor => VideoFrameVariant::Monitor, VideoToggleVariant::Bare => VideoFrameVariant::Bare }))
                )
        })
    })
}
