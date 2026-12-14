//! 1351 DelayPanel: an echo: the note length synced to the song or a tapped tempo, the feedback, ping-pong between sides, and the mix. (compose 39f40aa2)

use ely_nsh_base::{Size, StackVariant, TempoTapVariant, ToggleButtonVariant, knob, segmented_control, stack, tempo_tap, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DelayPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DelayPanelProps {
    /// The note lengths.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The length in use.
    #[prop(default)]
    pub note: Prop<u32>,
    /// The tempo it syncs to.
    #[prop(default)]
    pub tempo: Prop<f32>,
    /// The feedback, 0 to 1.
    #[prop(default)]
    pub feedback: Prop<f32>,
    /// The mix, 0 to 1.
    #[prop(default)]
    pub mix: Prop<f32>,
    /// Rubber or ink tap pad.
    #[prop(default)]
    pub variant: Prop<DelayPanelVariant>,
}

/// The looks of [`DelayPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DelayPanelVariant {
    /// A rubber pad.
    #[default]
    Rubber,
    /// An ink pad.
    Ink,
}

/// What a [`DelayPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DelayPanelEvent {
    /// Another length was chosen.
    #[args(length)]
    Note(u32),
    /// Taps set a new tempo.
    #[args(bpm)]
    Tempo(f32),
    /// A knob moved: 0 feedback, 1 mix.
    #[args(control, value)]
    Change(u32, f32),
    /// Ping-pong was switched.
    #[args(on)]
    PingPong(bool),
}

/// an echo: the note length synced to the song or a tapped tempo, the feedback, ping-pong between sides, and the mix.
#[component]
pub fn DelayPanel(props: DelayPanelProps, cx: Scope<DelayPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::DL_NOTE()).items(props.notes).value(props.note).size(Size::Small).on_change(move |i: &u32| cx.emit(DelayPanelEvent::Note(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            tempo_tap().label(copy::DL_TAP()).value(props.tempo).labels(split(copy::DL_TAP_WORDS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { DelayPanelVariant::Rubber => TempoTapVariant::Rubber, DelayPanelVariant::Ink => TempoTapVariant::Ink }))
                                .on_change(move |v: &f32| cx.emit(DelayPanelEvent::Tempo(*v)))
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    knob().label(copy::DL_FEEDBACK()).value(props.feedback).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(DelayPanelEvent::Change(0, *v)))
                                )
                                .child(
                                    knob().label(copy::DL_MIX()).value(props.mix).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(DelayPanelEvent::Change(1, *v)))
                                )
                        )
                )
                .child(
                    toggle_button().label(copy::DL_PINGPONG()).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(DelayPanelEvent::PingPong(*v)))
                )
        })
    })
}
