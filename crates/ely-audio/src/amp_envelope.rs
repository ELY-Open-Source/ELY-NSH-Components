//! 1314 AmpEnvelope: how a note's volume rises and falls: the attack, decay, sustain and release curve, the four as figures, and how much velocity changes the level. (compose 39f40aa2)

use ely_nsh_base::{EnvelopeEditorEvent, EnvelopeEditorVariant, KpiStripVariant, Size, StackVariant, envelope_editor, knob, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AmpEnvelope`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AmpEnvelopeProps {
    /// Attack, decay and release in seconds up to 2, and sustain 0 to 1, in A D S R order.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// How much velocity moves the level, 0 to 1.
    #[prop(default)]
    pub velocity: Prop<f32>,
    /// Outline or inverse screen.
    #[prop(default)]
    pub variant: Prop<AmpEnvelopeVariant>,
}

/// The looks of [`AmpEnvelope`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AmpEnvelopeVariant {
    /// An outlined screen.
    #[default]
    Outline,
    /// An inverse screen.
    Inverse,
}

/// What a [`AmpEnvelope`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AmpEnvelopeEvent {
    /// A stage changed: 0 attack, 1 decay, 2 sustain, 3 release.
    #[args(stage, value)]
    Change(u32, f32),
    /// The velocity amount moved.
    #[args(amount)]
    Velocity(f32),
}

/// how a note's volume rises and falls: the attack, decay, sustain and release curve, the four as figures, and how much velocity changes the level.
#[component]
pub fn AmpEnvelope(props: AmpEnvelopeProps, cx: Scope<AmpEnvelopeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let adsr = signal(props.values.get_untracked());
            effect(move || adsr.set(props.values.get()));
            let figures = move || adsr.with(|v| (0..4).map(|i| { let x = v.get(i).copied().unwrap_or(0.0); SharedString::from(if i == 2 { format!("{:.0}%", x * 100.0) } else { format!("{:.0} ms", x * 1000.0) }) }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    envelope_editor().label(copy::AE_CURVE()).values(Prop::bind(move || adsr.get())).labels(split(copy::AE_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AmpEnvelopeVariant::Outline => EnvelopeEditorVariant::Outline, AmpEnvelopeVariant::Inverse => EnvelopeEditorVariant::Inverse }))
                        .on_change(move |e: &EnvelopeEditorEvent| { let EnvelopeEditorEvent::Change(k, v) = e; adsr.update(|a| if let Some(x) = a.get_mut(*k as usize) { *x = *v }); cx.emit(AmpEnvelopeEvent::Change(*k, *v)) })
                )
                .child(
                    kpi_strip().label(copy::AE_FIGURES()).items(split(copy::AE_STAGES())).values(Prop::bind(figures)).variant(KpiStripVariant::Strip)
                )
                .child(
                    knob().label(copy::AE_VELOCITY()).value(props.velocity).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(AmpEnvelopeEvent::Velocity(*v)))
                )
        })
    })
}
