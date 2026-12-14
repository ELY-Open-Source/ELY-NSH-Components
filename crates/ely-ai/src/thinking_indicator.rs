//! 2530 ThinkingIndicator: the agent at work: a spinner, the step it is on, and the seconds it has spent. (compose 56501100)

use ely_nsh_base::{MonoReadoutVariant, Size, SpinnerVariant, StackVariant, label, mono_readout, spinner, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ThinkingIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ThinkingIndicatorProps {
    /// The step it is on.
    #[prop(default)]
    pub phase: Prop<SharedString>,
    /// Seconds spent.
    #[prop(default)]
    pub elapsed: Prop<f64>,
    /// Blocks, bars or dots.
    #[prop(default)]
    pub variant: Prop<ThinkingIndicatorVariant>,
}

/// The looks of [`ThinkingIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ThinkingIndicatorVariant {
    /// Blocks.
    #[default]
    Blocks,
    /// Bars.
    Bars,
    /// Dots.
    Dots,
}

/// the agent at work: a spinner, the step it is on, and the seconds it has spent.
#[component]
pub fn ThinkingIndicator(props: ThinkingIndicatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    spinner().label(copy::TI_LABEL()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ThinkingIndicatorVariant::Blocks => SpinnerVariant::Blocks, ThinkingIndicatorVariant::Bars => SpinnerVariant::Bars, ThinkingIndicatorVariant::Dots => SpinnerVariant::Dots }))
                )
                .child(
                    label().text(copy::TI_THINKING()).note(props.phase)
                )
                .child(
                    mono_readout().label(copy::TI_ELAPSED()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.elapsed.get())))).unit(copy::TI_SECONDS()).places(4u32).variant(MonoReadoutVariant::Frame).size(Size::Small)
                )
        })
    })
}
