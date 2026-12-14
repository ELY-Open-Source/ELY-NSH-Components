//! 1692 ChargeLimitSlider: how full to charge: the limit to drag from 50 to 100, the charge now against it, and why 80 suits daily use. (compose eaaaed5c)

use ely_nsh_base::{LedBarVariant, NumberRange, Size, SliderVariant, StackVariant, TextVariant, led_bar, slider, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargeLimitSlider`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargeLimitSliderProps {
    /// The limit, 50 to 100.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// The charge now, 0 to 1.
    #[prop(default)]
    pub charge: Prop<f32>,
    /// A bar or stepped slider.
    #[prop(default)]
    pub variant: Prop<ChargeLimitSliderVariant>,
}

/// The looks of [`ChargeLimitSlider`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargeLimitSliderVariant {
    /// A bar.
    #[default]
    Bar,
    /// Steps.
    Steps,
}

/// What a [`ChargeLimitSlider`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargeLimitSliderEvent {
    /// The limit moved.
    #[args(percent)]
    Change(f64),
}

/// how full to charge: the limit to drag from 50 to 100, the charge now against it, and why 80 suits daily use.
#[component]
pub fn ChargeLimitSlider(props: ChargeLimitSliderProps, cx: Scope<ChargeLimitSliderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let limit = signal(props.limit.get_untracked());
            effect(move || limit.set(props.limit.get()));
            stack().variant(StackVariant::Column)
                .child(
                    slider().label(copy::CM_LABEL()).format(copy::CM_PERCENT()).value(Prop::bind(move || vec![limit.get()])).range(NumberRange::new(50.0, 100.0, 5.0))
                        .variant(Prop::bind(move || match props.variant.get() { ChargeLimitSliderVariant::Bar => SliderVariant::Bar, ChargeLimitSliderVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| { let x = v.first().copied().unwrap_or(0.0); limit.set(x); cx.emit(ChargeLimitSliderEvent::Change(x)) })
                )
                .child(
                    led_bar().label(copy::CM_NOW()).value(props.charge).readout(copy::CM_NOW_READ()).segments(20).variant(LedBarVariant::Block).size(Size::Small)
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(if limit.get() > 90.0 { copy::CM_TRIP() } else { copy::CM_DAILY() }))).variant(TextVariant::Muted)
                )
        })
    })
}
