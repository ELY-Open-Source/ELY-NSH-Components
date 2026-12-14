//! 2542 VoiceModeOrb: voice mode: a ring that swells with the voice level, the live waveform, whether the agent is listening, thinking or speaking, and keys to mute and end. (compose 56501100)

use ely_nsh_base::{ButtonVariant, LedRingVariant, OscilloscopeVariant, Size, StackVariant, ToggleButtonVariant, button, label, led_ring, oscilloscope, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VoiceModeOrb`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoiceModeOrbProps {
    /// One period of the voice, -1 to 1.
    #[prop(default)]
    pub samples: Prop<Vec<f32>>,
    /// The voice level, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// 0 listening, 1 thinking, 2 speaking.
    #[prop(default)]
    pub phase: Prop<u32>,
    /// The microphone is muted.
    #[prop(default)]
    pub muted: Prop<bool>,
    /// Signal or ink.
    #[prop(default)]
    pub variant: Prop<VoiceModeOrbVariant>,
}

/// The looks of [`VoiceModeOrb`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoiceModeOrbVariant {
    /// Signal.
    #[default]
    Signal,
    /// Ink.
    Ink,
}

/// What a [`VoiceModeOrb`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceModeOrbEvent {
    /// Mute was turned on or off.
    #[args(muted)]
    Mute(bool),
    /// The session ended.
    End,
}

/// voice mode: a ring that swells with the voice level, the live waveform, whether the agent is listening, thinking or speaking, and keys to mute and end.
#[component]
pub fn VoiceModeOrb(props: VoiceModeOrbProps, cx: Scope<VoiceModeOrbEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_ring().label(copy::VO_LEVEL()).modes(split(copy::VO_RING())).value(props.level).readout(copy::VO_READOUT()).size(Size::Large)
                        .mode(Prop::bind(move || if props.phase.get() == 2 { 1u32 } else { 2u32 }))
                        .variant(Prop::bind(move || match props.variant.get() { VoiceModeOrbVariant::Signal => LedRingVariant::Signal, VoiceModeOrbVariant::Ink => LedRingVariant::Ink }))
                )
                .child(
                    oscilloscope().samples(props.samples).label(copy::VO_WAVE()).variant(OscilloscopeVariant::Outline).size(Size::Small)
                        .rate(Prop::bind(move || if props.muted.get() { 0.0 } else { 1.0 }))
                )
                .child(
                    label().note(copy::VO_HINT()).text(Prop::bind(move || split(copy::VO_PHASES()).get(props.phase.get() as usize).cloned().unwrap_or_default()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::VO_MUTE()).pressed(props.muted).variant(ToggleButtonVariant::Accent).on_change(move |on: &bool| cx.emit(VoiceModeOrbEvent::Mute(*on)))
                        )
                        .child(
                            button().label(copy::VO_END()).variant(ButtonVariant::Accent).on_press(move || cx.emit(VoiceModeOrbEvent::End))
                        )
                )
        })
    })
}
