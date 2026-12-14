//! 1660 PassengerScreen: the passenger's screen: the video it plays, and a switch that hides it from the driver. (compose eaaaed5c)

use ely_nsh_base::{StackVariant, VideoFrameVariant, stack, switch, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PassengerScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PassengerScreenProps {
    /// The video.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// What plays.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Hidden from the driver.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A monitor or bare frame.
    #[prop(default)]
    pub variant: Prop<PassengerScreenVariant>,
}

/// The looks of [`PassengerScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PassengerScreenVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// Bare.
    Bare,
}

/// What a [`PassengerScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PassengerScreenEvent {
    /// Play or pause was pressed.
    #[args(paused)]
    Pause(bool),
    /// The privacy switch changed.
    #[args(on)]
    Privacy(bool),
}

/// the passenger's screen: the video it plays, and a switch that hides it from the driver.
#[component]
pub fn PassengerScreen(props: PassengerScreenProps, cx: Scope<PassengerScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).title(props.title).live(copy::PG_LIVE()).paused(copy::PG_PAUSED()).play(copy::PG_PLAY()).pause(copy::PG_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { PassengerScreenVariant::Monitor => VideoFrameVariant::Monitor, PassengerScreenVariant::Bare => VideoFrameVariant::Bare }))
                        .on_pause(move |v: &bool| cx.emit(PassengerScreenEvent::Pause(*v)))
                )
                .child(
                    switch().label(copy::PG_PRIVACY()).hint(copy::PG_HINT()).on(copy::PG_ON()).off(copy::PG_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(PassengerScreenEvent::Privacy(*v)))
                )
        })
    })
}
