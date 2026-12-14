//! 1290 TakeLanes: the takes recorded over one passage: a key per take, the chosen take's waveform, a rating for it, and a key to keep it in the comp. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, WaveformVariant, button, rating, segmented_control, stack, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TakeLanes`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TakeLanesProps {
    /// The take names.
    #[prop(default)]
    pub takes: Prop<Vec<SharedString>>,
    /// Each take's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<Vec<f32>>>,
    /// The passage length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// The take shown.
    #[prop(default)]
    pub chosen: Prop<u32>,
    /// Paper or ink wave.
    #[prop(default)]
    pub variant: Prop<TakeLanesVariant>,
}

/// The looks of [`TakeLanes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TakeLanesVariant {
    /// A paper wave.
    #[default]
    Paper,
    /// An ink wave.
    Ink,
}

/// What a [`TakeLanes`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TakeLanesEvent {
    /// Another take was shown.
    #[args(take)]
    Choose(u32),
    /// A take was rated.
    #[args(take, stars)]
    Rate(u32, u32),
    /// A take was kept in the comp.
    #[args(take)]
    Keep(u32),
}

/// the takes recorded over one passage: a key per take, the chosen take's waveform, a rating for it, and a key to keep it in the comp.
#[component]
pub fn TakeLanes(props: TakeLanesProps, cx: Scope<TakeLanesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.chosen.get_untracked());
            effect(move || at.set(props.chosen.get()));
            let wave = dynamic(move || { let k = at.get(); waveform().label(props.takes.with(|t| t.get(k as usize).cloned().unwrap_or_default())).peaks(props.peaks.with(|p| p.get(k as usize).cloned().unwrap_or_default())).duration(props.duration.get()).labels(split(copy::TK_WORDS())).size(Size::Small)
                .variant(match props.variant.get() { TakeLanesVariant::Paper => WaveformVariant::Paper, TakeLanesVariant::Ink => WaveformVariant::Ink }).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TK_TAKES()).items(props.takes).value(Prop::bind(move || at.get())).size(Size::Small).on_change(move |i: &u32| { at.set(*i); cx.emit(TakeLanesEvent::Choose(*i)) })
                )
                .child(
                    wave
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            rating().label(copy::TK_RATING()).total(5).step(copy::TK_STAR()).format(copy::TK_STARS()).size(Size::Small).on_change(move |n: &u32| cx.emit(TakeLanesEvent::Rate(at.get(), *n)))
                        )
                        .child(
                            button().label(copy::TK_KEEP()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(TakeLanesEvent::Keep(at.get())))
                        )
                )
        })
    })
}
