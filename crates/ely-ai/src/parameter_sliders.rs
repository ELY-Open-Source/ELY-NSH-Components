//! 2586 ParameterSliders: the sampling settings: temperature, top p, the most tokens and the repeat penalty each on a slider, and a key to put them back. (compose 20975926)

use ely_nsh_base::{ButtonVariant, NumberRange, Size, SliderVariant, StackVariant, button, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParameterSliders`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParameterSlidersProps {
    /// The temperature, 0 to 2.
    #[prop(default)]
    pub temperature: Prop<f64>,
    /// Top p, 0 to 1.
    #[prop(default)]
    pub top: Prop<f64>,
    /// The most tokens to write.
    #[prop(default)]
    pub tokens: Prop<f64>,
    /// The repeat penalty, -2 to 2.
    #[prop(default)]
    pub penalty: Prop<f64>,
    /// A bar or steps.
    #[prop(default)]
    pub variant: Prop<ParameterSlidersVariant>,
}

/// The looks of [`ParameterSliders`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParameterSlidersVariant {
    /// A bar.
    #[default]
    Bar,
    /// Steps.
    Steps,
}

/// What a [`ParameterSliders`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParameterSlidersEvent {
    /// A setting changed.
    #[args(setting, value)]
    Change(u32, f64),
    /// Reset was pressed.
    Reset,
}

/// the sampling settings: temperature, top p, the most tokens and the repeat penalty each on a slider, and a key to put them back.
#[component]
pub fn ParameterSliders(props: ParameterSlidersProps, cx: Scope<ParameterSlidersEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { ParameterSlidersVariant::Bar => SliderVariant::Bar, ParameterSlidersVariant::Steps => SliderVariant::Steps };
            let send = move |k: u32, v: &Vec<f64>| if let Some(&x) = v.first() { cx.emit(ParameterSlidersEvent::Change(k, x)) };
            stack().variant(StackVariant::Column)
                .child(
                    slider().label(copy::PS_TEMPERATURE()).value(Prop::bind(move || vec![props.temperature.get()])).range(NumberRange::new(0.0, 2.0, 0.05)).format(copy::PS_DECIMAL()).variant(Prop::bind(look)).on_change(move |v: &Vec<f64>| send(0, v))
                )
                .child(
                    slider().label(copy::PS_TOP()).value(Prop::bind(move || vec![props.top.get()])).range(NumberRange::new(0.0, 1.0, 0.05)).format(copy::PS_DECIMAL()).variant(Prop::bind(look)).on_change(move |v: &Vec<f64>| send(1, v))
                )
                .child(
                    slider().label(copy::PS_TOKENS()).value(Prop::bind(move || vec![props.tokens.get()])).range(NumberRange::new(256.0, 8192.0, 256.0)).format(copy::PS_WHOLE()).variant(Prop::bind(look)).on_change(move |v: &Vec<f64>| send(2, v))
                )
                .child(
                    slider().label(copy::PS_PENALTY()).value(Prop::bind(move || vec![props.penalty.get()])).range(NumberRange::new(-2.0, 2.0, 0.1)).format(copy::PS_DECIMAL()).variant(Prop::bind(look)).on_change(move |v: &Vec<f64>| send(3, v))
                )
                .child(
                    button().label(copy::PS_RESET()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ParameterSlidersEvent::Reset))
                )
        })
    })
}
