//! 0629 QuantityStepper: how many to buy, stepped between one and the per-order limit, a note lighting when the limit is reached. (compose bb3b4726)

use ely_nsh_base::{LedIndicatorVariant, NumberFieldVariant, NumberRange, Size, StackVariant, TextVariant, led_indicator, number_field, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuantityStepper`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuantityStepperProps {
    /// The quantity.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The most one order may hold.
    #[prop(default)]
    pub max: Prop<u32>,
    /// Stepper keys or a spin box.
    #[prop(default)]
    pub variant: Prop<QuantityStepperVariant>,
    /// The box's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`QuantityStepper`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuantityStepperVariant {
    /// Keys either side.
    #[default]
    Stepper,
    /// A spin box.
    Spin,
}

/// What a [`QuantityStepper`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuantityStepperEvent {
    /// The quantity changed.
    #[args(quantity)]
    Change(u32),
}

/// how many to buy, stepped between one and the per-order limit, a note lighting when the limit is reached.
#[component]
pub fn QuantityStepper(props: QuantityStepperProps, cx: Scope<QuantityStepperEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let n = signal(1u32);
            effect(move || n.set(props.value.get().max(1)));
            stack().variant(StackVariant::Column)
                .child(
                    number_field().label(copy::QS_LABEL()).value(Prop::bind(move || n.get() as f64)).size(props.size)
                        .range(Prop::bind(move || NumberRange::new(1.0, props.max.get().max(1) as f64, 1.0)))
                        .variant(Prop::bind(move || match props.variant.get() { QuantityStepperVariant::Stepper => NumberFieldVariant::Stepper, QuantityStepperVariant::Spin => NumberFieldVariant::Spin }))
                        .on_change(move |x: &f64| { n.set(*x as u32); cx.emit(QuantityStepperEvent::Change(*x as u32)) })
                )
                .child(
                    led_indicator().label(copy::QS_LIMIT()).lit(Prop::bind(move || n.get() >= props.max.get())).on(copy::QS_AT_LIMIT()).off(copy::QS_UNDER()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::QS_NOTE().replace("{max}", &props.max.get().to_string()))))
                )
        })
    })
}
