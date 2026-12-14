//! 1364 TransientShaper: a transient shaper: the hit's wave, knobs to push or soften its attack and its tail, and the change in words. (compose 39f40aa2)

use ely_nsh_base::{Size, StackVariant, TextVariant, WaveformVariant, knob, stack, text, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransientShaper`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransientShaperProps {
    /// The hit's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The hit's length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// The attack change, -100 to 100 percent.
    #[prop(default)]
    pub attack: Prop<f32>,
    /// The tail change, -100 to 100 percent.
    #[prop(default)]
    pub sustain: Prop<f32>,
    /// Paper or ink wave.
    #[prop(default)]
    pub variant: Prop<TransientShaperVariant>,
}

/// The looks of [`TransientShaper`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransientShaperVariant {
    /// A paper wave.
    #[default]
    Paper,
    /// An ink wave.
    Ink,
}

/// What a [`TransientShaper`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransientShaperEvent {
    /// A knob moved: 0 attack, 1 sustain.
    #[args(control, percent)]
    Change(u32, f32),
}

/// a transient shaper: the hit's wave, knobs to push or soften its attack and its tail, and the change in words.
#[component]
pub fn TransientShaper(props: TransientShaperProps, cx: Scope<TransientShaperEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shape = signal((props.attack.get_untracked(), props.sustain.get_untracked()));
            let words = move || { let (a, s) = shape.get(); SharedString::from(copy::TX_SUMMARY().replace("{attack}", &format!("{a:+.0}")).replace("{sustain}", &format!("{s:+.0}"))) };
            stack().variant(StackVariant::Column)
                .child(
                    waveform().label(copy::TX_WAVE()).peaks(props.peaks).duration(props.duration).labels(split(copy::TX_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TransientShaperVariant::Paper => WaveformVariant::Paper, TransientShaperVariant::Ink => WaveformVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            knob().label(copy::TX_ATTACK()).value(Prop::bind(move || shape.get().0)).min(-100.0).max(100.0).step(1.0).on_change(move |v: &f32| { shape.update(|s| s.0 = *v); cx.emit(TransientShaperEvent::Change(0, *v)) })
                        )
                        .child(
                            knob().label(copy::TX_SUSTAIN()).value(Prop::bind(move || shape.get().1)).min(-100.0).max(100.0).step(1.0).on_change(move |v: &f32| { shape.update(|s| s.1 = *v); cx.emit(TransientShaperEvent::Change(1, *v)) })
                        )
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(words))
                )
        })
    })
}
