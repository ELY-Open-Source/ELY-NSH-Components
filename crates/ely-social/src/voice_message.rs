//! 1848 VoiceMessage: a voice note: a play key, its waveform with the playhead, the length, and a speed key that steps 1x, 1.5x and 2x. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CodeVariant, IconButtonVariant, IconGlyph, Size, StackVariant, WaveformVariant, button, code, icon_button, stack, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VoiceMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoiceMessageProps {
    /// The note's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// Its length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// On paper or ink.
    #[prop(default)]
    pub variant: Prop<VoiceMessageVariant>,
}

/// The looks of [`VoiceMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoiceMessageVariant {
    /// On paper.
    #[default]
    Paper,
    /// On ink.
    Ink,
}

/// What a [`VoiceMessage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceMessageEvent {
    /// Playback started or stopped.
    #[args(playing)]
    Play(bool),
    /// The speed changed: 0 1x, 1 1.5x, 2 2x.
    #[args(speed)]
    Speed(u32),
}

/// a voice note: a play key, its waveform with the playhead, the length, and a speed key that steps 1x, 1.5x and 2x.
#[component]
pub fn VoiceMessage(props: VoiceMessageProps, cx: Scope<VoiceMessageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let playing = signal(false);
            let speed = signal(0u32);
            stack().variant(StackVariant::Row)
                .child(
                    icon_button().variant(IconButtonVariant::Primary)
                        .glyph(Prop::bind(move || if playing.get() { IconGlyph::Pause } else { IconGlyph::Play }))
                        .label(Prop::bind(move || SharedString::from(if playing.get() { copy::VM_PAUSE() } else { copy::VM_PLAY() })))
                        .on_press(move || { playing.update(|p| *p = !*p); cx.emit(VoiceMessageEvent::Play(playing.get_untracked())) })
                )
                .child(
                    waveform().label(copy::VM_LABEL()).peaks(props.peaks).duration(props.duration).playing(playing).labels(split(copy::VM_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { VoiceMessageVariant::Paper => WaveformVariant::Paper, VoiceMessageVariant::Ink => WaveformVariant::Ink }))
                )
                .child(
                    code().variant(CodeVariant::Muted).text(Prop::bind(move || { let s = props.duration.get().max(0.0) as u32; SharedString::from(format!("{}:{:02}", s / 60, s % 60)) }))
                )
                .child(
                    button().variant(ButtonVariant::Outline).size(Size::Small)
                        .label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::VM_SPEEDS()).into_iter().nth(speed.get() as usize).unwrap_or_default())))
                        .on_press(move || { speed.update(|s| *s = (*s + 1) % 3); cx.emit(VoiceMessageEvent::Speed(speed.get_untracked())) })
                )
        })
    })
}
