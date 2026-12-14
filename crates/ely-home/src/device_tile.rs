//! 1524 DeviceTile: one device in a framed tile tagged with its room: its name, an online dot, and a key to switch it. (compose 7fde77d6)

use ely_nsh_base::{FrameVariant, Size, StackVariant, StatusDotVariant, TextVariant, ToggleButtonVariant, frame, stack, status_dot, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeviceTile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeviceTileProps {
    /// The device.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The room it is in.
    #[prop(default)]
    pub room: Prop<SharedString>,
    /// The device is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The device answers.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// Bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<DeviceTileVariant>,
}

/// The looks of [`DeviceTile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeviceTileVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// What a [`DeviceTile`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeviceTileEvent {
    /// The device was switched.
    #[args(on)]
    Power(bool),
}

/// one device in a framed tile tagged with its room: its name, an online dot, and a key to switch it.
#[component]
pub fn DeviceTile(props: DeviceTileProps, cx: Scope<DeviceTileEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.checked.get_untracked());
            effect(move || on.set(props.checked.get()));
            frame().tag(props.room)
                .variant(Prop::bind(move || match props.variant.get() { DeviceTileVariant::Bracket => FrameVariant::Bracket, DeviceTileVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            text().text(props.name).variant(TextVariant::Body)
                        )
                        .child(
                            status_dot().label(Prop::bind(move || SharedString::from(if props.connected.get() { copy::DT_ONLINE() } else { copy::DT_OFFLINE() }))).size(Size::Small)
                                .variant(Prop::bind(move || if props.connected.get() { StatusDotVariant::Online } else { StatusDotVariant::Offline }))
                        )
                        .child(
                            toggle_button().label(Prop::bind(move || SharedString::from(if on.get() { copy::DT_ON() } else { copy::DT_OFF() }))).pressed(Prop::bind(move || on.get())).size(Size::Small).variant(ToggleButtonVariant::Accent)
                                .on_change(move |v: &bool| { on.set(*v); cx.emit(DeviceTileEvent::Power(*v)) })
                        )
                )
        })
    })
}
