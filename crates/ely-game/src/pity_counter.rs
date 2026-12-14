//! 2155 PityCounter: how close the guarantee is: summons since the last top prize on a dial, the share of the way to the sure one as LEDs, and when the odds start rising. (compose d6285785)

use ely_nsh_base::{CaptionVariant, LedBarVariant, Size, StackVariant, analog_gauge, caption, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PityCounter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PityCounterProps {
    /// Summons since the last top prize.
    #[prop(default)]
    pub pulls: Prop<u32>,
    /// Summons that guarantee one.
    #[prop(default)]
    pub hard: Prop<u32>,
    /// Summons after which the odds rise.
    #[prop(default)]
    pub soft: Prop<u32>,
    /// Block or dot LEDs.
    #[prop(default)]
    pub variant: Prop<PityCounterVariant>,
}

/// The looks of [`PityCounter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PityCounterVariant {
    /// Block LEDs.
    #[default]
    Block,
    /// Dot LEDs.
    Dot,
}

/// how close the guarantee is: summons since the last top prize on a dial, the share of the way to the sure one as LEDs, and when the odds start rising.
#[component]
pub fn PityCounter(props: PityCounterProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    analog_gauge().label(copy::PY_LABEL()).value(Prop::bind(move || props.pulls.get() as f32)).min(0.0).max(Prop::bind(move || props.hard.get().max(1) as f32)).size(Size::Small)
                )
                .child(
                    led_bar().label(copy::PY_TO_SURE()).segments(16u32).readout(copy::PY_READOUT())
                        .value(Prop::bind(move || (props.pulls.get() as f32 / props.hard.get().max(1) as f32).min(1.0)))
                        .variant(Prop::bind(move || match props.variant.get() { PityCounterVariant::Block => LedBarVariant::Block, PityCounterVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    caption().variant(CaptionVariant::Note)
                        .text(Prop::bind(move || SharedString::from(if props.pulls.get() >= props.soft.get() { copy::PY_RISING().to_string() } else { copy::PY_UNTIL().replace("{n}", &(props.soft.get() - props.pulls.get()).to_string()) })))
                )
        })
    })
}
