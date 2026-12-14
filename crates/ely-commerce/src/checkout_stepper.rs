//! 0633 CheckoutStepper: where the shopper is in checkout as stops along a line, stepped back and on with keys at either end. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, StepIndicatorVariant, button, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CheckoutStepper`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CheckoutStepperProps {
    /// The checkout's steps.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// The current step.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Stops or numbered stops.
    #[prop(default)]
    pub variant: Prop<CheckoutStepperVariant>,
    /// The stops' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CheckoutStepper`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CheckoutStepperVariant {
    /// Plain stops.
    #[default]
    Stops,
    /// Numbered stops.
    Numbered,
}

/// What a [`CheckoutStepper`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckoutStepperEvent {
    /// Another step was reached.
    #[args(step)]
    Change(u32),
}

/// where the shopper is in checkout as stops along a line, stepped back and on with keys at either end.
#[component]
pub fn CheckoutStepper(props: CheckoutStepperProps, cx: Scope<CheckoutStepperEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            effect(move || at.set(props.value.get()));
            let go = move |i: u32| { at.set(i); cx.emit(CheckoutStepperEvent::Change(i)) };
            let last = move || props.steps.with(|s| s.len().saturating_sub(1) as u32);
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(props.steps).value(Prop::bind(move || at.get())).step_label(copy::CK_STEP()).complete(copy::CK_DONE()).current(copy::CK_NOW()).upcoming(copy::CK_NEXT()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { CheckoutStepperVariant::Stops => StepIndicatorVariant::Stops, CheckoutStepperVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CK_BACK()).variant(ButtonVariant::Quiet).disabled(Prop::bind(move || at.get() == 0)).on_press(move || go(at.get().saturating_sub(1)))
                        )
                        .child(
                            button().label(copy::CK_CONTINUE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get() >= last())).on_press(move || go((at.get() + 1).min(last())))
                        )
                )
        })
    })
}
