//! 1448 ShutterSpeedDial: the shutter speed on a wheel, with the same speed as a shutter angle for the frame rate. (compose dd463052)

use ely_nsh_base::{MonoReadoutVariant, PickerWheelEvent, PickerWheelVariant, Size, StackVariant, mono_readout, picker_wheel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShutterSpeedDial`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShutterSpeedDialProps {
    /// The speeds as fractions, slow to fast.
    #[prop(default)]
    pub speeds: Prop<Vec<SharedString>>,
    /// The speed chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Frames per second, for the angle.
    #[prop(default)]
    pub fps: Prop<f64>,
    /// A drum or flat wheel.
    #[prop(default)]
    pub variant: Prop<ShutterSpeedDialVariant>,
}

/// The looks of [`ShutterSpeedDial`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShutterSpeedDialVariant {
    /// A drum.
    #[default]
    Drum,
    /// A flat wheel.
    Flat,
}

/// What a [`ShutterSpeedDial`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShutterSpeedDialEvent {
    /// Another speed was chosen.
    #[args(speed)]
    Change(u32),
}

/// the shutter speed on a wheel, with the same speed as a shutter angle for the frame rate.
#[component]
pub fn ShutterSpeedDial(props: ShutterSpeedDialProps, cx: Scope<ShutterSpeedDialEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let chosen = signal(props.value.get_untracked());
            effect(move || chosen.set(props.value.get()));
            let angle = move || { let s = props.speeds.with(|s| s.get(chosen.get() as usize).cloned().unwrap_or_default()); let d = s.rsplit('/').next().and_then(|d| d.parse::<f64>().ok()).unwrap_or(0.0); SharedString::from(if d > 0.0 { format!("{:.0}", 360.0 * props.fps.get() / d) } else { "—".into() }) };
            stack().variant(StackVariant::Row)
                .child(
                    picker_wheel().label(copy::SD_LABEL()).names(split(copy::SD_COLUMN())).columns(Prop::bind(move || vec![props.speeds.get()])).values(Prop::bind(move || vec![chosen.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { ShutterSpeedDialVariant::Drum => PickerWheelVariant::Drum, ShutterSpeedDialVariant::Flat => PickerWheelVariant::Flat }))
                        .on_change(move |e: &PickerWheelEvent| { let PickerWheelEvent::Change(_, i) = e; chosen.set(*i); cx.emit(ShutterSpeedDialEvent::Change(*i)) })
                )
                .child(
                    mono_readout().label(copy::SD_ANGLE()).value(Prop::bind(angle)).unit(copy::SD_DEGREES()).places(4).variant(MonoReadoutVariant::Lcd).size(Size::Small)
                )
        })
    })
}
