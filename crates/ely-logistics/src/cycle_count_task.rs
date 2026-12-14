//! 0732 CycleCountTask: a blind count of one bin: the bin and item, the count entered without the system's figure, then the variance and a reason once submitted. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CardVariant, NumberDisplayVariant, NumberFieldVariant, NumberRange, StackVariant, button, card, number_display, number_field, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CycleCountTask`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CycleCountTaskProps {
    /// The bin counted.
    #[prop(default)]
    pub bin: Prop<SharedString>,
    /// The item in it.
    #[prop(default)]
    pub sku: Prop<SharedString>,
    /// What the system holds.
    #[prop(default)]
    pub system: Prop<f64>,
    /// A spin or stepper count.
    #[prop(default)]
    pub variant: Prop<CycleCountTaskVariant>,
}

/// The looks of [`CycleCountTask`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CycleCountTaskVariant {
    /// A spin field.
    #[default]
    Spin,
    /// A stepper.
    Stepper,
}

/// What a [`CycleCountTask`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CycleCountTaskEvent {
    /// The count was submitted.
    #[args(counted, reason)]
    Submit(f64, u32),
}

/// a blind count of one bin: the bin and item, the count entered without the system's figure, then the variance and a reason once submitted.
#[component]
pub fn CycleCountTask(props: CycleCountTaskProps, cx: Scope<CycleCountTaskEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let counted = signal(0.0f64);
            let reason = signal(0u32);
            let done = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let after = dynamic(move || if !done.get() { stack().into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(number_display().label(copy::CC_VARIANCE()).value(counted.get() - props.system.get()).decimals(0).variant(NumberDisplayVariant::Delta))
                    .child(radio_group().label(copy::CC_REASON()).items(split(copy::CC_REASONS())).value(reason.get()).on_change(move |i: &u32| { reason.set(*i); cx.emit(CycleCountTaskEvent::Submit(counted.get(), *i)) }))
                    .into_element()
            });
            card().title(props.bin).meta(props.sku).variant(CardVariant::Outline)
                .child(
                    number_field().label(copy::CC_COUNT()).value(Prop::bind(move || counted.get())).range(NumberRange::new(0.0, 99999.0, 1.0))
                        .variant(Prop::bind(move || match props.variant.get() { CycleCountTaskVariant::Spin => NumberFieldVariant::Spin, CycleCountTaskVariant::Stepper => NumberFieldVariant::Stepper }))
                        .on_change(move |x: &f64| counted.set(*x))
                )
                .child(
                    button().label(copy::CC_SUBMIT()).variant(ButtonVariant::Primary).on_press(move || { done.set(true); cx.emit(CycleCountTaskEvent::Submit(counted.get(), reason.get())) })
                )
                .child(
                    after
                )
        })
    })
}
