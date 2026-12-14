//! 1682 WiperSettings: the wipers: the speed on a click knob, how keen the rain sensor is, and a key to wash the screen. (compose eaaaed5c)

use ely_nsh_base::{NumberRange, Size, SliderVariant, StackVariant, SteppedKnobVariant, button, slider, stack, stepped_knob};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WiperSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WiperSettingsProps {
    /// The position: 0 off, 1 auto, 2 low, 3 high.
    #[prop(default)]
    pub speed: Prop<u32>,
    /// The rain sensor, 1 to 5.
    #[prop(default)]
    pub sensitivity: Prop<f64>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<WiperSettingsVariant>,
}

/// The looks of [`WiperSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WiperSettingsVariant {
    /// An outline knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`WiperSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WiperSettingsEvent {
    /// The knob was turned.
    #[args(speed)]
    Speed(u32),
    /// The sensor level moved.
    #[args(level)]
    Sensitivity(f64),
    /// Wash was pressed.
    Wash,
}

/// the wipers: the speed on a click knob, how keen the rain sensor is, and a key to wash the screen.
#[component]
pub fn WiperSettings(props: WiperSettingsProps, cx: Scope<WiperSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stepped_knob().label(copy::WI_SPEED()).positions(split(copy::WI_SPEEDS())).value(props.speed)
                        .variant(Prop::bind(move || match props.variant.get() { WiperSettingsVariant::Outline => SteppedKnobVariant::Outline, WiperSettingsVariant::Inverse => SteppedKnobVariant::Inverse }))
                        .on_change(move |i: &u32| cx.emit(WiperSettingsEvent::Speed(*i)))
                )
                .child(
                    slider().label(copy::WI_SENSOR()).format(copy::WI_LEVEL()).value(Prop::bind(move || vec![props.sensitivity.get()])).range(NumberRange::new(1.0, 5.0, 1.0)).variant(SliderVariant::Steps).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(WiperSettingsEvent::Sensitivity(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    button().label(copy::WI_WASH()).on_press(move || cx.emit(WiperSettingsEvent::Wash))
                )
        })
    })
}
