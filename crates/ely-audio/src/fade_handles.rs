//! 1339 FadeHandles: fades at a clip's ends: the clip's wave, the fade in and fade out lengths on two sliders, and the fade curve shape. (compose 39f40aa2)

use ely_nsh_base::{NumberRange, Size, SliderVariant, StackVariant, WaveformVariant, segmented_control, slider, stack, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FadeHandles`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FadeHandlesProps {
    /// The clip's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The clip length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// The fade in and fade out in ms.
    #[prop(default)]
    pub fades: Prop<Vec<f64>>,
    /// Paper or ink wave.
    #[prop(default)]
    pub variant: Prop<FadeHandlesVariant>,
}

/// The looks of [`FadeHandles`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FadeHandlesVariant {
    /// A paper wave.
    #[default]
    Paper,
    /// An ink wave.
    Ink,
}

/// What a [`FadeHandles`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FadeHandlesEvent {
    /// A fade moved: 0 in, 1 out.
    #[args(end, ms)]
    Fade(u32, f64),
    /// The curve changed: linear, exponential, S curve.
    #[args(shape)]
    Shape(u32),
}

/// fades at a clip's ends: the clip's wave, the fade in and fade out lengths on two sliders, and the fade curve shape.
#[component]
pub fn FadeHandles(props: FadeHandlesProps, cx: Scope<FadeHandlesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let longest = move || (props.duration.get() as f64 * 500.0).max(10.0);
            let ends = dynamic(move || stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::FH_ENDS()).into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
                slider().label(n).format(copy::FH_MS()).value(vec![props.fades.with(|f| f.get(i as usize).copied().unwrap_or(0.0))]).range(NumberRange::new(0.0, longest(), 1.0)).variant(SliderVariant::Bar).size(Size::Small)
                    .on_change(move |v: &Vec<f64>| cx.emit(FadeHandlesEvent::Fade(i, v.first().copied().unwrap_or(0.0)))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    waveform().label(copy::FH_CLIP()).peaks(props.peaks).duration(props.duration).labels(split(copy::FH_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { FadeHandlesVariant::Paper => WaveformVariant::Paper, FadeHandlesVariant::Ink => WaveformVariant::Ink }))
                )
                .child(
                    ends
                )
                .child(
                    segmented_control().label(copy::FH_SHAPE()).items(split(copy::FH_SHAPES())).size(Size::Small).on_change(move |i: &u32| cx.emit(FadeHandlesEvent::Shape(*i)))
                )
        })
    })
}
