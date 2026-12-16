//! 2192 SetpointInput: a setpoint to enter: the value with its limits and unit, the process value beside it, how far apart they are, and a key to send it. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, CaptionVariant, HeadingVariant, NumberFieldVariant, NumberRange, StackVariant, button, caption, heading, mono_readout, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SetpointInput`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SetpointInputProps {
    /// The loop tag.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// The setpoint.
    #[prop(default)]
    pub setpoint: Prop<f64>,
    /// The process value.
    #[prop(default)]
    pub pv: Prop<f64>,
    /// The lowest setpoint.
    #[prop(default)]
    pub min: Prop<f64>,
    /// The highest setpoint.
    #[prop(default)]
    pub max: Prop<f64>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Spin or stepper.
    #[prop(default)]
    pub variant: Prop<SetpointInputVariant>,
}

/// The looks of [`SetpointInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SetpointInputVariant {
    /// A spin field.
    #[default]
    Spin,
    /// A stepper.
    Stepper,
}

/// What a [`SetpointInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SetpointInputEvent {
    /// The setpoint was sent.
    #[args(setpoint)]
    Apply(f64),
}

/// a setpoint to enter: the value with its limits and unit, the process value beside it, how far apart they are, and a key to send it.
#[component]
pub fn SetpointInput(props: SetpointInputProps, cx: Scope<SetpointInputEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let sp = signal(props.setpoint.get_untracked());
            effect(move || sp.set(props.setpoint.get()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.tag).variant(HeadingVariant::Section)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::SI_SETPOINT()).value(Prop::bind(move || sp.get())).range(Prop::bind(move || NumberRange::new(props.min.get(), props.max.get().max(props.min.get()), 0.1)))
                                .units(Prop::bind(move || vec![props.unit.get()]))
                                .variant(Prop::bind(move || match props.variant.get() { SetpointInputVariant::Spin => NumberFieldVariant::Spin, SetpointInputVariant::Stepper => NumberFieldVariant::Stepper }))
                                .on_change(move |v: &f64| sp.set(*v))
                        )
                        .child(
                            mono_readout().label(copy::SI_PV()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.pv.get())))).unit(props.unit).places(6u32)
                        )
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::SI_DEVIATION().replace("{n}", &format!("{:+.1}", props.pv.get() - sp.get())).replace("{unit}", &props.unit.get()))))
                )
                .child(
                    button().label(copy::SI_SEND()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SetpointInputEvent::Apply(sp.get_untracked())))
                )
        })
    })
}
