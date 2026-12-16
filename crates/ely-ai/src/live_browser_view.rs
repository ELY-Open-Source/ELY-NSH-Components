//! 2556 LiveBrowserView: the agent's browser live: the address it is on, the page as it streams with what the agent is doing, and keys to take over or stop. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CodeVariant, IconGlyph, IconVariant, Size, StackVariant, VideoFrameVariant, button, code, icon, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LiveBrowserView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LiveBrowserViewProps {
    /// The address.
    #[prop(default)]
    pub url: Prop<SharedString>,
    /// The page stream.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// What the agent is doing.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// A monitor or bare.
    #[prop(default)]
    pub variant: Prop<LiveBrowserViewVariant>,
}

/// The looks of [`LiveBrowserView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LiveBrowserViewVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// Bare.
    Bare,
}

/// What a [`LiveBrowserView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LiveBrowserViewEvent {
    /// Take over was pressed.
    TakeOver,
    /// Stop was pressed.
    Stop,
    /// The view was paused or resumed.
    #[args(paused)]
    Pause(bool),
}

/// the agent's browser live: the address it is on, the page as it streams with what the agent is doing, and keys to take over or stop.
#[component]
pub fn LiveBrowserView(props: LiveBrowserViewProps, cx: Scope<LiveBrowserViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon().glyph(IconGlyph::Pointer).label(Some(SharedString::from(copy::LB_DRIVING()))).variant(IconVariant::Muted).size(Size::Small)
                        )
                        .child(
                            code().text(props.url).variant(CodeVariant::Muted)
                        )
                )
                .child(
                    video_frame().src(props.src).title(props.action).timecode(copy::LB_TIME()).live(copy::LB_LIVE()).paused(copy::LB_PAUSED()).play(copy::LB_PLAY()).pause(copy::LB_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { LiveBrowserViewVariant::Monitor => VideoFrameVariant::Monitor, LiveBrowserViewVariant::Bare => VideoFrameVariant::Bare }))
                        .on_pause(move |p: &bool| cx.emit(LiveBrowserViewEvent::Pause(*p)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::LB_TAKE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(LiveBrowserViewEvent::TakeOver))
                        )
                        .child(
                            button().label(copy::LB_STOP()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(LiveBrowserViewEvent::Stop))
                        )
                )
        })
    })
}
