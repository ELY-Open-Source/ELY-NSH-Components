//! 1312 OscillatorSection: one oscillator: its wave shape, coarse and fine tuning on a double knob, its level as a fader, and a lamp while it sounds. (compose 39f40aa2)

use ely_nsh_base::{DualKnobEvent, ModeSelectorVariant, Size, StackVariant, dual_knob, fader, mode_selector, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OscillatorSection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OscillatorSectionProps {
    /// The wave shape names.
    #[prop(default)]
    pub waves: Prop<Vec<SharedString>>,
    /// The shape in use.
    #[prop(default)]
    pub wave: Prop<u32>,
    /// The coarse tune, 0 to 1 over ±24 semitones.
    #[prop(default)]
    pub coarse: Prop<f32>,
    /// The fine tune, 0 to 1 over ±50 cents.
    #[prop(default)]
    pub fine: Prop<f32>,
    /// The level, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// Bone or ink selector.
    #[prop(default)]
    pub variant: Prop<OscillatorSectionVariant>,
}

/// The looks of [`OscillatorSection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OscillatorSectionVariant {
    /// A bone selector.
    #[default]
    Bone,
    /// An ink selector.
    Ink,
}

/// What a [`OscillatorSection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OscillatorSectionEvent {
    /// Another shape was chosen.
    #[args(shape)]
    Wave(u32),
    /// A tune ring moved: 0 coarse, 1 fine.
    #[args(ring, value)]
    Tune(u32, f32),
    /// The level moved.
    #[args(level)]
    Level(f32),
}

/// one oscillator: its wave shape, coarse and fine tuning on a double knob, its level as a fader, and a lamp while it sounds.
#[component]
pub fn OscillatorSection(props: OscillatorSectionProps, cx: Scope<OscillatorSectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    mode_selector().label(copy::OS_WAVE()).modes(props.waves).value(props.wave).labels(split(copy::OS_WAVE_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { OscillatorSectionVariant::Bone => ModeSelectorVariant::Bone, OscillatorSectionVariant::Ink => ModeSelectorVariant::Ink }))
                        .on_change(move |i: &u32| cx.emit(OscillatorSectionEvent::Wave(*i)))
                )
                .child(
                    dual_knob().labels(split(copy::OS_TUNE())).outer(props.coarse).inner(props.fine).size(Size::Small)
                        .on_change(move |e: &DualKnobEvent| { let DualKnobEvent::Change(k, v) = e; cx.emit(OscillatorSectionEvent::Tune(*k, *v)) })
                )
                .child(
                    fader().label(copy::OS_LEVEL()).value(props.level).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(OscillatorSectionEvent::Level(*v)))
                )
        })
    })
}
