//! 1285 TransportBar: the transport across the top: play, stop and record keys, the tape position, the tempo with a tap key, and the click on or off. (compose 39f40aa2)

use ely_nsh_base::{BpmDisplayVariant, Size, StackVariant, TapeCounterVariant, ToggleButtonVariant, TransportKeyVariant, bpm_display, stack, tape_counter, toggle_button, transport_key};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransportBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransportBarProps {
    /// The transport runs.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The tape count.
    #[prop(default)]
    pub position: Prop<i32>,
    /// Beats per minute.
    #[prop(default)]
    pub tempo: Prop<f32>,
    /// The click is on.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// Keys or strip.
    #[prop(default)]
    pub variant: Prop<TransportBarVariant>,
}

/// The looks of [`TransportBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransportBarVariant {
    /// Separate keys.
    #[default]
    Keys,
    /// One strip.
    Strip,
}

/// What a [`TransportBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransportBarEvent {
    /// The transport started or stopped.
    #[args(running)]
    Play(bool),
    /// Record was armed or disarmed.
    #[args(armed)]
    Record(bool),
    /// Taps set a new tempo.
    #[args(tempo)]
    Tempo(f32),
    /// The click was switched.
    #[args(on)]
    Click(bool),
    /// The counter was zeroed.
    Zero,
}

/// the transport across the top: play, stop and record keys, the tape position, the tempo with a tap key, and the click on or off.
#[component]
pub fn TransportBar(props: TransportBarProps, cx: Scope<TransportBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let running = signal(props.playing.get_untracked());
            effect(move || running.set(props.playing.get()));
            stack().variant(StackVariant::Row)
                .child(
                    transport_key().labels(split(copy::TB_KEYS())).playing(Prop::bind(move || running.get()))
                        .variant(Prop::bind(move || match props.variant.get() { TransportBarVariant::Keys => TransportKeyVariant::Keys, TransportBarVariant::Strip => TransportKeyVariant::Strip }))
                        .on_play(move || { running.set(true); cx.emit(TransportBarEvent::Play(true)) })
                        .on_pause(move || { running.set(false); cx.emit(TransportBarEvent::Play(false)) })
                        .on_stop(move || { running.set(false); cx.emit(TransportBarEvent::Play(false)) })
                        .on_record(move |v: &bool| cx.emit(TransportBarEvent::Record(*v)))
                )
                .child(
                    tape_counter().label(copy::TB_COUNTER()).value(props.position).labels(split(copy::TB_COUNTER_WORDS())).variant(TapeCounterVariant::Drum).size(Size::Small).on_reset(move || cx.emit(TransportBarEvent::Zero))
                )
                .child(
                    bpm_display().label(copy::TB_TEMPO()).value(props.tempo).labels(split(copy::TB_TEMPO_WORDS())).variant(BpmDisplayVariant::Led).size(Size::Small).on_change(move |v: &f32| cx.emit(TransportBarEvent::Tempo(*v)))
                )
                .child(
                    toggle_button().label(copy::TB_CLICK()).pressed(props.pressed).variant(ToggleButtonVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(TransportBarEvent::Click(*v)))
                )
        })
    })
}
