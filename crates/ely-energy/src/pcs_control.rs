//! 2342 PcsControl: the power conversion system: a power key, its grid mode, the active and reactive power to hold, and a key to apply them. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, ModeSelectorVariant, NumberFieldVariant, NumberRange, SliderVariant, StackVariant, button, mode_selector, number_field, power_toggle, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PcsControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PcsControlProps {
    /// Running.
    #[prop(default)]
    pub running: Prop<bool>,
    /// The grid mode.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The active power setpoint, in kW.
    #[prop(default)]
    pub active: Prop<f64>,
    /// The reactive power setpoint, in kvar.
    #[prop(default)]
    pub reactive: Prop<f64>,
    /// Bone or ink.
    #[prop(default)]
    pub variant: Prop<PcsControlVariant>,
}

/// The looks of [`PcsControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PcsControlVariant {
    /// Bone.
    #[default]
    Bone,
    /// Ink.
    Ink,
}

/// What a [`PcsControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PcsControlEvent {
    /// Run was switched.
    #[args(run)]
    Run(bool),
    /// The grid mode changed.
    #[args(mode)]
    Mode(u32),
    /// The setpoints were applied.
    #[args(active, reactive)]
    Apply(f64, f64),
}

/// the power conversion system: a power key, its grid mode, the active and reactive power to hold, and a key to apply them.
#[component]
pub fn PcsControl(props: PcsControlProps, cx: Scope<PcsControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let p = signal(props.active.get_untracked());
            effect(move || p.set(props.active.get()));
            let q = signal(props.reactive.get_untracked());
            effect(move || q.set(props.reactive.get()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            power_toggle().label(copy::PS_RUN()).on(copy::PS_ON()).off(copy::PS_OFF()).checked(props.running).on_change(move |b: &bool| cx.emit(PcsControlEvent::Run(*b)))
                        )
                        .child(
                            mode_selector().label(copy::PS_MODE()).modes(split(copy::PS_MODES())).value(props.mode).labels(split(copy::PS_MODE_WORDS()))
                                .variant(Prop::bind(move || match props.variant.get() { PcsControlVariant::Bone => ModeSelectorVariant::Bone, PcsControlVariant::Ink => ModeSelectorVariant::Ink }))
                                .on_change(move |i: &u32| cx.emit(PcsControlEvent::Mode(*i)))
                        )
                )
                .child(
                    number_field().label(copy::PS_ACTIVE()).hint(copy::PS_ACTIVE_HINT()).value(Prop::bind(move || p.get())).range(NumberRange::new(-2500.0, 2500.0, 10.0)).units(vec![SharedString::from(copy::PS_KW())]).variant(NumberFieldVariant::Unit)
                        .on_change(move |v: &f64| p.set(*v))
                )
                .child(
                    slider().label(copy::PS_REACTIVE()).value(Prop::bind(move || vec![q.get()])).range(NumberRange::new(-1000.0, 1000.0, 10.0)).format(copy::PS_KVAR()).variant(SliderVariant::Bar)
                        .on_change(move |v: &Vec<f64>| if let Some(&x) = v.first() { q.set(x) })
                )
                .child(
                    button().label(copy::PS_APPLY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PcsControlEvent::Apply(p.get_untracked(), q.get_untracked())))
                )
        })
    })
}
