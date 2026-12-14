//! 1320 DrumMachine: a step drum machine: play and stop, the tempo, the pattern slots, and a row of sixteen steps per drum with an accent row. (compose 39f40aa2)

use ely_nsh_base::{BpmDisplayVariant, PatternGridVariant, Size, StackVariant, StepSequencerEvent, StepSequencerVariant, ToggleButtonVariant, bpm_display, pattern_grid, stack, step_sequencer, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DrumMachine`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrumMachineProps {
    /// The drum names, top to bottom.
    #[prop(default)]
    pub drums: Prop<Vec<SharedString>>,
    /// One 16-bit step mask per drum, then the accent row.
    #[prop(default)]
    pub steps: Prop<Vec<u32>>,
    /// The pattern slot names.
    #[prop(default)]
    pub patterns: Prop<Vec<SharedString>>,
    /// Beats per minute.
    #[prop(default)]
    pub tempo: Prop<f32>,
    /// Paper or ink steps.
    #[prop(default)]
    pub variant: Prop<DrumMachineVariant>,
}

/// The looks of [`DrumMachine`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DrumMachineVariant {
    /// Paper steps.
    #[default]
    Paper,
    /// Ink steps.
    Ink,
}

/// What a [`DrumMachine`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrumMachineEvent {
    /// A step was switched.
    #[args(drum, step, on)]
    Toggle(u32, u32, bool),
    /// It started or stopped.
    #[args(running)]
    Play(bool),
    /// A pattern was queued.
    #[args(slot)]
    Pattern(u32),
}

/// a step drum machine: play and stop, the tempo, the pattern slots, and a row of sixteen steps per drum with an accent row.
#[component]
pub fn DrumMachine(props: DrumMachineProps, cx: Scope<DrumMachineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let running = signal(false);
            let look = move || props.variant.get() == DrumMachineVariant::Ink;
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::DM_PLAY()).pressed(Prop::bind(move || running.get())).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| { running.set(*v); cx.emit(DrumMachineEvent::Play(*v)) })
                        )
                        .child(
                            bpm_display().label(copy::DM_TEMPO()).value(props.tempo).labels(split(copy::DM_TEMPO_WORDS())).variant(BpmDisplayVariant::Led).size(Size::Small)
                        )
                )
                .child(
                    pattern_grid().label(copy::DM_PATTERNS()).patterns(props.patterns).labels(split(copy::DM_PATTERN_WORDS())).tempo(props.tempo).size(Size::Small)
                        .variant(Prop::bind(move || if look() { PatternGridVariant::Ink } else { PatternGridVariant::Paper }))
                        .on_queue(move |i: &u32| cx.emit(DrumMachineEvent::Pattern(*i)))
                )
                .child(
                    step_sequencer().label(copy::DM_STEPS()).tracks(props.drums).values(props.steps).labels(split(copy::DM_STEP_WORDS())).playing(Prop::bind(move || running.get())).tempo(props.tempo).size(Size::Small)
                        .variant(Prop::bind(move || if look() { StepSequencerVariant::Ink } else { StepSequencerVariant::Paper }))
                        .on_toggle(move |e: &StepSequencerEvent| { let StepSequencerEvent::Toggle(d, s, on) = e; cx.emit(DrumMachineEvent::Toggle(*d, *s, *on)) })
                )
        })
    })
}
