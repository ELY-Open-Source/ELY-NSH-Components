//! 0959 ScreenShareStage: what the presenter is sharing: the shared screen live, who is presenting, how many are watching, and keys to ask for control or stop the share. (compose 06b0671c)

use ely_nsh_base::{AvatarGroupVariant, AvatarVariant, ButtonVariant, Size, StackVariant, TextVariant, VideoFrameVariant, avatar, avatar_group, button, stack, text, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScreenShareStage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScreenShareStageProps {
    /// The shared screen's stream.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// What is shared.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Who is presenting.
    #[prop(default)]
    pub presenter: Prop<SharedString>,
    /// Who is watching.
    #[prop(default)]
    pub viewers: Prop<Vec<SharedString>>,
    /// This side is sharing its screen.
    #[prop(default)]
    pub live: Prop<bool>,
    /// Monitor or bare frame.
    #[prop(default)]
    pub variant: Prop<ScreenShareStageVariant>,
}

/// The looks of [`ScreenShareStage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScreenShareStageVariant {
    /// A monitor frame.
    #[default]
    Monitor,
    /// Bare.
    Bare,
}

/// What a [`ScreenShareStage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScreenShareStageEvent {
    /// Control was asked for.
    Request,
    /// Sharing was stopped.
    Stop,
}

/// what the presenter is sharing: the shared screen live, who is presenting, how many are watching, and keys to ask for control or stop the share.
#[component]
pub fn ScreenShareStage(props: ScreenShareStageProps, cx: Scope<ScreenShareStageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.presenter).variant(AvatarVariant::Square).size(Size::Small)
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::SS_PRESENTING().replace("{name}", &props.presenter.get())))).variant(TextVariant::Body)
                        )
                        .child(
                            avatar_group().names(props.viewers).label(copy::SS_VIEWERS()).max(5).overflow(copy::SS_OVERFLOW()).more(copy::SS_MORE()).variant(AvatarGroupVariant::Row).size(Size::Small)
                        )
                )
                .child(
                    video_frame().src(props.src).title(props.title).timecode(copy::SS_TIMECODE()).live(copy::SS_LIVE()).paused(copy::SS_PAUSED()).play(copy::SS_PLAY()).pause(copy::SS_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { ScreenShareStageVariant::Monitor => VideoFrameVariant::Monitor, ScreenShareStageVariant::Bare => VideoFrameVariant::Bare }))
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(if props.live.get() { copy::SS_STOP() } else { copy::SS_REQUEST() })))
                        .variant(Prop::bind(move || if props.live.get() { ButtonVariant::Accent } else { ButtonVariant::Outline }))
                        .on_press(move || cx.emit(if props.live.get() { ScreenShareStageEvent::Stop } else { ScreenShareStageEvent::Request }))
                )
        })
    })
}
