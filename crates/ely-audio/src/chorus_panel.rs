//! 1357 ChorusPanel: a chorus: the wobble's shape, rate and depth, the number of voices, and the mix. (compose 39f40aa2)

use ely_nsh_base::{LfoShapeVariant, Size, StackVariant, knob, lfo_shape, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChorusPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChorusPanelProps {
    /// The wobble shape.
    #[prop(default)]
    pub shape: Prop<u32>,
    /// The rate in Hz and the depth, 0 to 1.
    #[prop(default)]
    pub motion: Prop<Vec<f32>>,
    /// The voice count chosen.
    #[prop(default)]
    pub voices: Prop<u32>,
    /// The mix, 0 to 1.
    #[prop(default)]
    pub mix: Prop<f32>,
    /// Inverse or outline screen.
    #[prop(default)]
    pub variant: Prop<ChorusPanelVariant>,
}

/// The looks of [`ChorusPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChorusPanelVariant {
    /// An inverse screen.
    #[default]
    Inverse,
    /// An outlined screen.
    Outline,
}

/// What a [`ChorusPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChorusPanelEvent {
    /// Another shape was chosen.
    #[args(shape)]
    Shape(u32),
    /// The rate moved.
    #[args(hz)]
    Rate(f32),
    /// The depth moved.
    #[args(depth)]
    Depth(f32),
    /// Another voice count was chosen.
    #[args(voices)]
    Voices(u32),
    /// The mix moved.
    #[args(mix)]
    Mix(f32),
}

/// a chorus: the wobble's shape, rate and depth, the number of voices, and the mix.
#[component]
pub fn ChorusPanel(props: ChorusPanelProps, cx: Scope<ChorusPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    lfo_shape().label(copy::CR_LFO()).shapes(split(copy::CR_SHAPES())).value(props.shape).values(props.motion).labels(split(copy::CR_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ChorusPanelVariant::Inverse => LfoShapeVariant::Inverse, ChorusPanelVariant::Outline => LfoShapeVariant::Outline }))
                        .on_shape(move |i: &u32| cx.emit(ChorusPanelEvent::Shape(*i)))
                        .on_rate(move |v: &f32| cx.emit(ChorusPanelEvent::Rate(*v)))
                        .on_depth(move |v: &f32| cx.emit(ChorusPanelEvent::Depth(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::CR_VOICES()).items(split(copy::CR_VOICE_COUNTS())).value(props.voices).size(Size::Small).on_change(move |i: &u32| cx.emit(ChorusPanelEvent::Voices(*i)))
                        )
                        .child(
                            knob().label(copy::CR_MIX()).value(props.mix).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(ChorusPanelEvent::Mix(*v)))
                        )
                )
        })
    })
}
