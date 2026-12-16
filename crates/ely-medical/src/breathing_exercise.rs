//! 0924 BreathingExercise: a guided breathing exercise: the pattern and the number of rounds picked, the current phase from inhale to hold on stops, the phase filling on a ring, and a key to start or stop. (compose 7c58d73b)

use ely_nsh_base::{NumberFieldVariant, NumberRange, PanelVariant, ProgressRingVariant, Size, ToggleButtonVariant, number_field, panel, progress_ring, segmented_control, step_indicator, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BreathingExercise`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BreathingExerciseProps {
    /// The current phase: 0 inhale, 1 hold, 2 exhale, 3 hold.
    #[prop(default)]
    pub phase: Prop<u32>,
    /// How far through the phase, 0 to 1.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// Rounds finished.
    #[prop(default)]
    pub done: Prop<u32>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<BreathingExerciseVariant>,
    /// The ring's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`BreathingExercise`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BreathingExerciseVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`BreathingExercise`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreathingExerciseEvent {
    /// The exercise was started.
    #[args(pattern, rounds)]
    Start(u32, f64),
    /// The exercise was stopped.
    Stop,
}

/// a guided breathing exercise: the pattern and the number of rounds picked, the current phase from inhale to hold on stops, the phase filling on a ring, and a key to start or stop.
#[component]
pub fn BreathingExercise(props: BreathingExerciseProps, cx: Scope<BreathingExerciseEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pattern = signal(0u32);
            let rounds = signal(4.0f64);
            let running = signal(false);
            panel().title(copy::BE_TITLE()).meta(Prop::bind(move || SharedString::from(copy::BE_DONE().replace("{n}", &props.done.get().to_string())))).variant(PanelVariant::Inset)
                .child(
                    segmented_control().label(copy::BE_PATTERN()).items(split(copy::BE_PATTERNS())).value(Prop::bind(move || pattern.get())).disabled(Prop::bind(move || running.get())).on_change(move |i: &u32| pattern.set(*i))
                )
                .child(
                    number_field().label(copy::BE_ROUNDS()).value(Prop::bind(move || rounds.get())).range(NumberRange::new(1.0, 20.0, 1.0)).variant(NumberFieldVariant::Stepper).disabled(Prop::bind(move || running.get())).on_change(move |x: &f64| rounds.set(*x))
                )
                .child(
                    progress_ring().label(copy::BE_RING()).value(Prop::bind(move || props.progress.get() * 100.0)).format(copy::BE_PERCENT()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { BreathingExerciseVariant::Ticks => ProgressRingVariant::Ticks, BreathingExerciseVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    step_indicator().items(split(copy::BE_PHASES())).value(props.phase).step_label(copy::BE_STEP()).complete(copy::BE_PAST()).current(copy::BE_NOW()).upcoming(copy::BE_NEXT())
                )
                .child(
                    toggle_button().label(copy::BE_START()).pressed(Prop::bind(move || running.get())).variant(ToggleButtonVariant::Accent)
                        .on_change(move |b: &bool| { running.set(*b); cx.emit(if *b { BreathingExerciseEvent::Start(pattern.get(), rounds.get()) } else { BreathingExerciseEvent::Stop }) })
                )
        })
    })
}
