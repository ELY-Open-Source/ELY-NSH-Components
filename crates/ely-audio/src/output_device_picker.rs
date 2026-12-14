//! 1378 OutputDevicePicker: where the sound comes out: the devices with their kind, a dot for the one connected, and that device's volume. (compose 39f40aa2)

use ely_nsh_base::{RadioGroupVariant, Size, StackVariant, StatusDotVariant, TextVariant, VolumeControlVariant, radio_group, stack, status_dot, text, volume_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutputDevicePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutputDevicePickerProps {
    /// The output devices.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// Each device's kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// The device in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The device's volume, 0 to 1.
    #[prop(default)]
    pub volume: Prop<f64>,
    /// Bar or meter volume.
    #[prop(default)]
    pub variant: Prop<OutputDevicePickerVariant>,
}

/// The looks of [`OutputDevicePicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutputDevicePickerVariant {
    /// A bar.
    #[default]
    Bar,
    /// A meter.
    Meter,
}

/// What a [`OutputDevicePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OutputDevicePickerEvent {
    /// Another device was chosen.
    #[args(device)]
    Choose(u32),
    /// The volume moved.
    #[args(level)]
    Volume(f64),
}

/// where the sound comes out: the devices with their kind, a dot for the one connected, and that device's volume.
#[component]
pub fn OutputDevicePicker(props: OutputDevicePickerProps, cx: Scope<OutputDevicePickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.value.get_untracked());
            effect(move || at.set(props.value.get()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            status_dot().label(Prop::bind(move || props.devices.with(|d| d.get(at.get() as usize).cloned().unwrap_or_default()))).variant(StatusDotVariant::Online).size(Size::Small)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(copy::OD_CONNECTED())
                        )
                )
                .child(
                    radio_group().label(copy::OD_LABEL()).items(props.devices).hints(props.kinds).value(Prop::bind(move || at.get())).variant(RadioGroupVariant::List).size(Size::Small)
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(OutputDevicePickerEvent::Choose(*i)) })
                )
                .child(
                    volume_control().label(copy::OD_VOLUME()).value(props.volume).mute(copy::OD_MUTE()).unmute(copy::OD_UNMUTE())
                        .variant(Prop::bind(move || match props.variant.get() { OutputDevicePickerVariant::Bar => VolumeControlVariant::Bar, OutputDevicePickerVariant::Meter => VolumeControlVariant::Meter }))
                        .on_change(move |v: &f64| cx.emit(OutputDevicePickerEvent::Volume(*v)))
                )
        })
    })
}
