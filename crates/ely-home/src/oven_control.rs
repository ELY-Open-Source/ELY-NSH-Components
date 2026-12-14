//! 1516 OvenControl: the oven: the heating mode, a dial for the temperature, and the timer. (compose 7fde77d6)

use ely_nsh_base::{ModeSelectorVariant, Size, StackVariant, knob, mode_selector, stack, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OvenControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OvenControlProps {
    /// The mode: 0 bake, 1 fan, 2 grill, 3 defrost.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The temperature in °C, 50 to 250.
    #[prop(default)]
    pub target: Prop<f32>,
    /// The timer, as HH:MM.
    #[prop(default)]
    pub timer: Prop<SharedString>,
    /// Bone or ink mode keys.
    #[prop(default)]
    pub variant: Prop<OvenControlVariant>,
}

/// The looks of [`OvenControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OvenControlVariant {
    /// Bone keys.
    #[default]
    Bone,
    /// Ink keys.
    Ink,
}

/// What a [`OvenControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OvenControlEvent {
    /// The mode changed.
    #[args(mode)]
    Mode(u32),
    /// The temperature moved.
    #[args(celsius)]
    Target(f32),
    /// The timer changed.
    #[args(time)]
    Timer(String),
}

/// the oven: the heating mode, a dial for the temperature, and the timer.
#[component]
pub fn OvenControl(props: OvenControlProps, cx: Scope<OvenControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    mode_selector().label(copy::OV_MODE()).modes(split(copy::OV_MODES())).value(props.mode).labels(split(copy::OV_MODE_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { OvenControlVariant::Bone => ModeSelectorVariant::Bone, OvenControlVariant::Ink => ModeSelectorVariant::Ink }))
                        .on_change(move |i: &u32| cx.emit(OvenControlEvent::Mode(*i)))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            knob().label(copy::OV_TEMP()).value(props.target).min(50.0).max(250.0).step(5.0).on_change(move |v: &f32| cx.emit(OvenControlEvent::Target(*v)))
                        )
                        .child(
                            time_picker().label(copy::OV_TIMER()).value(props.timer).min("00:00").max("05:00").size(Size::Small).on_change(move |t: &String| cx.emit(OvenControlEvent::Timer(t.clone())))
                        )
                )
        })
    })
}
