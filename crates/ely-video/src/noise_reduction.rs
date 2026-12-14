//! 1422 NoiseReduction: the denoiser: one ring for luma and its cap for chroma, the frames to look across, motion estimation, and the picture before and after. (compose dd463052)

use ely_nsh_base::{DualKnobEvent, DualKnobVariant, ImageCompareVariant, Size, StackVariant, ToggleChipVariant, dual_knob, image_compare, segmented_control, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NoiseReduction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NoiseReductionProps {
    /// The luma strength, 0 to 1.
    #[prop(default)]
    pub luma: Prop<f32>,
    /// The chroma strength, 0 to 1.
    #[prop(default)]
    pub chroma: Prop<f32>,
    /// The picture before.
    #[prop(default)]
    pub before: Prop<SharedString>,
    /// The picture denoised.
    #[prop(default)]
    pub after: Prop<SharedString>,
    /// Outline or inverse ring.
    #[prop(default)]
    pub variant: Prop<NoiseReductionVariant>,
}

/// The looks of [`NoiseReduction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NoiseReductionVariant {
    /// An outline ring.
    #[default]
    Outline,
    /// An inverse ring.
    Inverse,
}

/// What a [`NoiseReduction`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NoiseReductionEvent {
    /// A strength moved: 0 luma, 1 chroma.
    #[args(ring, value)]
    Change(u32, f32),
    /// The frames to look across changed.
    #[args(frames)]
    Frames(u32),
    /// Motion estimation was switched.
    #[args(on)]
    Motion(bool),
}

/// the denoiser: one ring for luma and its cap for chroma, the frames to look across, motion estimation, and the picture before and after.
#[component]
pub fn NoiseReduction(props: NoiseReductionProps, cx: Scope<NoiseReductionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dual_knob().labels(split(copy::NR_RINGS())).outer(props.luma).inner(props.chroma).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { NoiseReductionVariant::Outline => DualKnobVariant::Outline, NoiseReductionVariant::Inverse => DualKnobVariant::Inverse }))
                                .on_change(move |e: &DualKnobEvent| { let DualKnobEvent::Change(i, v) = e; cx.emit(NoiseReductionEvent::Change(*i, *v)) })
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    segmented_control().label(copy::NR_FRAMES()).items(split(copy::NR_FRAME_COUNTS())).size(Size::Small).on_change(move |i: &u32| cx.emit(NoiseReductionEvent::Frames(*i)))
                                )
                                .child(
                                    toggle_chip().label(copy::NR_MOTION()).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(NoiseReductionEvent::Motion(*v)))
                                )
                        )
                )
                .child(
                    image_compare().before(props.before).after(props.after).labels(split(copy::NR_SIDES())).value(0.5).ratio(1.78).variant(ImageCompareVariant::Fade)
                )
        })
    })
}
