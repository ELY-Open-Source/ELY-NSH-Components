//! 0944 PronunciationPractice: saying a phrase aloud: the phrase and how it sounds, the learner's last take as a waveform, a key held to record, and the match score on a lamp bar. (compose 06b0671c)

use ely_nsh_base::{BlockquoteVariant, HoldButtonVariant, LedBarVariant, StackVariant, WaveformVariant, blockquote, hold_button, led_bar, stack, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PronunciationPractice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PronunciationPracticeProps {
    /// The phrase to say.
    #[prop(default)]
    pub phrase: Prop<SharedString>,
    /// How it sounds, in IPA.
    #[prop(default)]
    pub sound: Prop<SharedString>,
    /// The last take's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// How close the last take was, 0 to 1.
    #[prop(default)]
    pub score: Prop<f32>,
    /// Paper or ink lane.
    #[prop(default)]
    pub variant: Prop<PronunciationPracticeVariant>,
}

/// The looks of [`PronunciationPractice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PronunciationPracticeVariant {
    /// A paper lane.
    #[default]
    Paper,
    /// An ink lane.
    Ink,
}

/// What a [`PronunciationPractice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PronunciationPracticeEvent {
    /// A take was recorded.
    Record,
}

/// saying a phrase aloud: the phrase and how it sounds, the learner's last take as a waveform, a key held to record, and the match score on a lamp bar.
#[component]
pub fn PronunciationPractice(props: PronunciationPracticeProps, cx: Scope<PronunciationPracticeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    blockquote().text(props.phrase).cite(props.sound).variant(BlockquoteVariant::Mark)
                )
                .child(
                    waveform().label(copy::PP_TAKE()).peaks(props.peaks).duration(Prop::bind(move || props.peaks.with(|p| p.len() as f32 / 20.0))).labels(split(copy::PP_WAVE()))
                        .variant(Prop::bind(move || match props.variant.get() { PronunciationPracticeVariant::Paper => WaveformVariant::Paper, PronunciationPracticeVariant::Ink => WaveformVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            hold_button().label(copy::PP_RECORD()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(PronunciationPracticeEvent::Record))
                        )
                        .child(
                            led_bar().label(copy::PP_SCORE()).value(props.score).readout(copy::PP_READOUT()).segments(10).variant(LedBarVariant::Block)
                        )
                )
        })
    })
}
