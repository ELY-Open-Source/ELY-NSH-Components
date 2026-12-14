//! 1303 StereoWidthControl: how wide a sound spreads: a width knob from mono to double, the width as a figure, a key to check in mono, and the side level as LEDs. (compose 39f40aa2)

use ely_nsh_base::{KnobVariant, LedBarVariant, Size, StackVariant, ToggleButtonVariant, knob, led_bar, mono_readout, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StereoWidthControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StereoWidthControlProps {
    /// The width in percent, 0 mono to 200.
    #[prop(default)]
    pub width: Prop<f32>,
    /// The side level, 0 to 1.
    #[prop(default)]
    pub side: Prop<f32>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<StereoWidthControlVariant>,
}

/// The looks of [`StereoWidthControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StereoWidthControlVariant {
    /// An outlined knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`StereoWidthControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StereoWidthControlEvent {
    /// The width moved.
    #[args(percent)]
    Change(f32),
    /// The mono check was switched.
    #[args(on)]
    Mono(bool),
}

/// how wide a sound spreads: a width knob from mono to double, the width as a figure, a key to check in mono, and the side level as LEDs.
#[component]
pub fn StereoWidthControl(props: StereoWidthControlProps, cx: Scope<StereoWidthControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let width = signal(props.width.get_untracked());
            effect(move || width.set(props.width.get()));
            stack().variant(StackVariant::Row)
                .child(
                    knob().label(copy::SW_WIDTH()).value(Prop::bind(move || width.get())).min(0.0).max(200.0).step(1.0)
                        .variant(Prop::bind(move || match props.variant.get() { StereoWidthControlVariant::Outline => KnobVariant::Outline, StereoWidthControlVariant::Inverse => KnobVariant::Inverse }))
                        .on_change(move |v: &f32| { width.set(*v); cx.emit(StereoWidthControlEvent::Change(*v)) })
                )
                .child(
                    mono_readout().label(copy::SW_READOUT()).value(Prop::bind(move || SharedString::from(format!("{:.0}", width.get())))).unit(copy::SW_UNIT()).places(4).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            led_bar().label(copy::SW_SIDE()).value(props.side).readout(copy::SW_SIDE_READOUT()).segments(12).variant(LedBarVariant::Dot).size(Size::Small)
                        )
                        .child(
                            toggle_button().label(copy::SW_MONO()).variant(ToggleButtonVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(StereoWidthControlEvent::Mono(*v)))
                        )
                )
        })
    })
}
