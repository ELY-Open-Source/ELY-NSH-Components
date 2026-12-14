//! 1294 PanKnob: where a sound sits left to right: the pan knob, the position as L, C or R with a number, and a key to center it. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, KnobVariant, Size, StackVariant, button, knob, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PanKnob`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PanKnobProps {
    /// What the knob pans.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The pan, -1 left to 1 right.
    #[prop(default)]
    pub value: Prop<f32>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<PanKnobVariant>,
}

/// The looks of [`PanKnob`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PanKnobVariant {
    /// An outlined knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`PanKnob`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PanKnobEvent {
    /// The pan moved.
    #[args(pan)]
    Change(f32),
}

/// where a sound sits left to right: the pan knob, the position as L, C or R with a number, and a key to center it.
#[component]
pub fn PanKnob(props: PanKnobProps, cx: Scope<PanKnobEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pan = signal(props.value.get_untracked());
            effect(move || pan.set(props.value.get()));
            let readout = move || { let p = (pan.get() * 100.0).round() as i32; let side = ely_nsh_base::copy::parts(copy::PK_SIDES()).into_iter().nth(if p < 0 { 0 } else if p == 0 { 1 } else { 2 }).unwrap_or_default(); SharedString::from(if p == 0 { side.to_string() } else { format!("{side}{}", p.abs()) }) };
            stack().variant(StackVariant::Column)
                .child(
                    knob().label(props.name).value(Prop::bind(move || pan.get())).min(-1.0).max(1.0).step(0.01)
                        .variant(Prop::bind(move || match props.variant.get() { PanKnobVariant::Outline => KnobVariant::Outline, PanKnobVariant::Inverse => KnobVariant::Inverse }))
                        .on_change(move |v: &f32| { pan.set(*v); cx.emit(PanKnobEvent::Change(*v)) })
                )
                .child(
                    mono_readout().label(copy::PK_POSITION()).value(Prop::bind(readout)).places(4).size(Size::Small)
                )
                .child(
                    button().label(copy::PK_CENTER()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { pan.set(0.0); cx.emit(PanKnobEvent::Change(0.0)) })
                )
        })
    })
}
