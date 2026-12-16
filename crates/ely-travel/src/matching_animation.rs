//! 1734 MatchingAnimation: finding a driver: a ring of blocks turning, a scanning bar, how long the search has run, and a key to stop looking. (compose cd2e5442)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ProgressBarVariant, Size, SpinnerVariant, StackVariant, button, heading, progress_bar, spinner, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MatchingAnimation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MatchingAnimationProps {
    /// How far the search has gone, 0 to 100.
    #[prop(default)]
    pub searched: Prop<f64>,
    /// Drivers asked so far.
    #[prop(default)]
    pub drivers: Prop<u32>,
    /// Blocks or dots.
    #[prop(default)]
    pub variant: Prop<MatchingAnimationVariant>,
}

/// The looks of [`MatchingAnimation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MatchingAnimationVariant {
    /// Turning blocks.
    #[default]
    Blocks,
    /// Scanning dots.
    Dots,
}

/// What a [`MatchingAnimation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MatchingAnimationEvent {
    /// Stop looking was pressed.
    Stop,
}

/// finding a driver: a ring of blocks turning, a scanning bar, how long the search has run, and a key to stop looking.
#[component]
pub fn MatchingAnimation(props: MatchingAnimationProps, cx: Scope<MatchingAnimationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Center)
                .child(
                    spinner().label(copy::MA_LOOKING()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { MatchingAnimationVariant::Blocks => SpinnerVariant::Blocks, MatchingAnimationVariant::Dots => SpinnerVariant::Dots }))
                )
                .child(
                    heading().text(copy::MA_TITLE()).variant(HeadingVariant::Title)
                )
                .child(
                    progress_bar().label(Prop::bind(move || SharedString::from(copy::MA_ASKED().replace("{n}", &props.drivers.get().to_string())))).value(props.searched).format(copy::MA_PERCENT()).variant(ProgressBarVariant::Scan)
                )
                .child(
                    button().label(copy::MA_STOP()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(MatchingAnimationEvent::Stop))
                )
        })
    })
}
