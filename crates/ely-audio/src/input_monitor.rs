//! 1332 InputMonitor: hearing the input while recording: off, auto or always, the monitor volume with a mute key, and the input level. (compose 39f40aa2)

use ely_nsh_base::{PeakMeterVariant, Size, StackVariant, VolumeControlVariant, peak_meter, segmented_control, stack, volume_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InputMonitor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InputMonitorProps {
    /// The monitor modes: off, auto, on.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The mode in use.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The monitor volume, 0 to 1.
    #[prop(default)]
    pub volume: Prop<f64>,
    /// The input level in dBFS, -60 to 0.
    #[prop(default)]
    pub level: Prop<f32>,
    /// Bar or meter volume.
    #[prop(default)]
    pub variant: Prop<InputMonitorVariant>,
}

/// The looks of [`InputMonitor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InputMonitorVariant {
    /// A bar.
    #[default]
    Bar,
    /// A meter.
    Meter,
}

/// What a [`InputMonitor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputMonitorEvent {
    /// Another mode was chosen.
    #[args(mode)]
    Mode(u32),
    /// The volume moved.
    #[args(volume)]
    Volume(f64),
    /// The monitor was muted.
    #[args(on)]
    Mute(bool),
}

/// hearing the input while recording: off, auto or always, the monitor volume with a mute key, and the input level.
#[component]
pub fn InputMonitor(props: InputMonitorProps, cx: Scope<InputMonitorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::IM_MODE()).items(props.modes).value(props.mode).size(Size::Small).on_change(move |i: &u32| cx.emit(InputMonitorEvent::Mode(*i)))
                )
                .child(
                    volume_control().label(copy::IM_VOLUME()).value(props.volume).mute(copy::IM_MUTE()).unmute(copy::IM_UNMUTE()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { InputMonitorVariant::Bar => VolumeControlVariant::Bar, InputMonitorVariant::Meter => VolumeControlVariant::Meter }))
                        .on_change(move |v: &f64| cx.emit(InputMonitorEvent::Volume(*v)))
                        .on_mute(move |v: &bool| cx.emit(InputMonitorEvent::Mute(*v)))
                )
                .child(
                    peak_meter().label(copy::IM_LEVEL()).channels(split(copy::IM_CHANNEL())).values(Prop::bind(move || vec![props.level.get()])).labels(split(copy::IM_LEVEL_WORDS())).variant(PeakMeterVariant::Mono).size(Size::Small)
                )
        })
    })
}
