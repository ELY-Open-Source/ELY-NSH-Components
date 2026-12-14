//! 2087 RoundTimer: the round's clock on a segment readout, the round of the best of, and a warning in the last ten seconds. (compose d6285785)

use ely_nsh_base::{CaptionVariant, SegmentDisplayVariant, Size, StackVariant, caption, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoundTimer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoundTimerProps {
    /// Seconds left.
    #[prop(default)]
    pub seconds: Prop<u32>,
    /// The round, from 1.
    #[prop(default)]
    pub round: Prop<u32>,
    /// How many rounds there are.
    #[prop(default)]
    pub rounds: Prop<u32>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<RoundTimerVariant>,
}

/// The looks of [`RoundTimer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoundTimerVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// the round's clock on a segment readout, the round of the best of, and a warning in the last ten seconds.
#[component]
pub fn RoundTimer(props: RoundTimerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    caption().variant(CaptionVariant::Figure)
                        .text(Prop::bind(move || SharedString::from(copy::RT_ROUND().replace("{n}", &props.round.get().to_string()).replace("{total}", &props.rounds.get().to_string()))))
                )
                .child(
                    segment_display().label(copy::RT_LABEL()).places(5u32).size(Size::Large)
                        .value(Prop::bind(move || { let s = props.seconds.get(); SharedString::from(format!("{}:{:02}", s / 60, s % 60)) }))
                        .variant(Prop::bind(move || match props.variant.get() { RoundTimerVariant::Led => SegmentDisplayVariant::Led, RoundTimerVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(if props.seconds.get() <= 10 { copy::RT_HURRY() } else { SharedString::default() }))).variant(CaptionVariant::Note)
                )
        })
    })
}
