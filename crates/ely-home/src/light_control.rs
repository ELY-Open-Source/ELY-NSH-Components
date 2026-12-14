//! 1501 LightControl: one light: a power key with its state, and the brightness to drag. (compose 7fde77d6)

use ely_nsh_base::{NumberRange, Size, SliderVariant, StackVariant, power_toggle, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LightControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LightControlProps {
    /// The light's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The light is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The brightness, 1 to 100.
    #[prop(default)]
    pub level: Prop<f64>,
    /// A bar or stepped rail.
    #[prop(default)]
    pub variant: Prop<LightControlVariant>,
}

/// The looks of [`LightControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LightControlVariant {
    /// A bar.
    #[default]
    Bar,
    /// A stepped rail.
    Steps,
}

/// What a [`LightControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LightControlEvent {
    /// The light was switched.
    #[args(on)]
    Power(bool),
    /// The brightness moved.
    #[args(percent)]
    Level(f64),
}

/// one light: a power key with its state, and the brightness to drag.
#[component]
pub fn LightControl(props: LightControlProps, cx: Scope<LightControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    power_toggle().label(props.name).on(copy::LC_ON()).off(copy::LC_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(LightControlEvent::Power(*v)))
                )
                .child(
                    slider().label(copy::LC_LEVEL()).format(copy::LC_PERCENT()).value(Prop::bind(move || vec![props.level.get()])).range(NumberRange::new(1.0, 100.0, 1.0)).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { LightControlVariant::Bar => SliderVariant::Bar, LightControlVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| cx.emit(LightControlEvent::Level(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
