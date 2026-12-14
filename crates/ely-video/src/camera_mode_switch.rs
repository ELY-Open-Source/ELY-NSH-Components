//! 1459 CameraModeSwitch: the camera mode on a knob to turn and push: photo, video, slow motion, time-lapse and portrait. (compose dd463052)

use ely_nsh_base::{PushEncoderVariant, push_encoder};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CameraModeSwitch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CameraModeSwitchProps {
    /// The modes.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The mode in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Window or panel knob.
    #[prop(default)]
    pub variant: Prop<CameraModeSwitchVariant>,
}

/// The looks of [`CameraModeSwitch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CameraModeSwitchVariant {
    /// A knob with a window.
    #[default]
    Window,
    /// A panel knob.
    Panel,
}

/// What a [`CameraModeSwitch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CameraModeSwitchEvent {
    /// The knob turned to a mode.
    #[args(mode)]
    Browse(u32),
    /// A mode was set.
    #[args(mode)]
    Change(u32),
}

/// the camera mode on a knob to turn and push: photo, video, slow motion, time-lapse and portrait.
#[component]
pub fn CameraModeSwitch(props: CameraModeSwitchProps, cx: Scope<CameraModeSwitchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            push_encoder().label(copy::CA_LABEL()).options(props.modes).labels(split(copy::CA_WORDS())).value(props.value)
                .variant(Prop::bind(move || match props.variant.get() { CameraModeSwitchVariant::Window => PushEncoderVariant::Window, CameraModeSwitchVariant::Panel => PushEncoderVariant::Panel }))
                .on_change(move |i: &u32| cx.emit(CameraModeSwitchEvent::Browse(*i)))
                .on_push(move |i: &u32| cx.emit(CameraModeSwitchEvent::Change(*i)))
        })
    })
}
