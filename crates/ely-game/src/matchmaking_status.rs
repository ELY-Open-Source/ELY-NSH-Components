//! 2131 MatchmakingStatus: searching for a match: a turning mark, the time searched, the usual wait, the mode and region, and a key to stop searching. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, CardVariant, SegmentDisplayVariant, Size, SpinnerVariant, StackVariant, button, caption, card, segment_display, spinner, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MatchmakingStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MatchmakingStatusProps {
    /// Seconds searched.
    #[prop(default)]
    pub searched: Prop<u32>,
    /// The usual wait.
    #[prop(default)]
    pub usual: Prop<SharedString>,
    /// The mode searched for.
    #[prop(default)]
    pub mode: Prop<SharedString>,
    /// The region.
    #[prop(default)]
    pub region: Prop<SharedString>,
    /// Blocks, bars or dots.
    #[prop(default)]
    pub variant: Prop<MatchmakingStatusVariant>,
}

/// The looks of [`MatchmakingStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MatchmakingStatusVariant {
    /// Blocks.
    #[default]
    Blocks,
    /// Bars.
    Bars,
    /// Dots.
    Dots,
}

/// What a [`MatchmakingStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MatchmakingStatusEvent {
    /// The search was stopped.
    Cancel,
}

/// searching for a match: a turning mark, the time searched, the usual wait, the mode and region, and a key to stop searching.
#[component]
pub fn MatchmakingStatus(props: MatchmakingStatusProps, cx: Scope<MatchmakingStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(copy::MS_TITLE()).variant(CardVariant::Outline)
                .meta(Prop::bind(move || SharedString::from(copy::MS_WHERE().replace("{mode}", &props.mode.get()).replace("{region}", &props.region.get()))))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            spinner().label(copy::MS_SEARCHING()).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { MatchmakingStatusVariant::Blocks => SpinnerVariant::Blocks, MatchmakingStatusVariant::Bars => SpinnerVariant::Bars, MatchmakingStatusVariant::Dots => SpinnerVariant::Dots }))
                        )
                        .child(
                            segment_display().label(copy::MS_ELAPSED()).places(5u32).variant(SegmentDisplayVariant::Lcd)
                                .value(Prop::bind(move || { let s = props.searched.get(); SharedString::from(format!("{}:{:02}", s / 60, s % 60)) }))
                        )
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::MS_USUAL().replace("{time}", &props.usual.get())))).variant(CaptionVariant::Note)
                )
                .child(
                    button().label(copy::MS_CANCEL()).variant(ButtonVariant::Outline).on_press(move || cx.emit(MatchmakingStatusEvent::Cancel))
                )
        })
    })
}
