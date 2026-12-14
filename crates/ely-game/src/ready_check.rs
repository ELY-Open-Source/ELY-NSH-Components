//! 2132 ReadyCheck: a match is found: a ring running out the seconds to answer, how many have accepted as lamps, and keys to accept or decline. (compose d6285785)

use ely_nsh_base::{ButtonVariant, PageIndicatorLedsVariant, PanelVariant, Size, StackVariant, button, page_indicator_leds, panel, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReadyCheck`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReadyCheckProps {
    /// Seconds left to answer.
    #[prop(default)]
    pub left: Prop<f64>,
    /// Seconds given.
    #[prop(default)]
    pub total: Prop<f64>,
    /// Players who accepted.
    #[prop(default)]
    pub accepted: Prop<u32>,
    /// Players in the match.
    #[prop(default)]
    pub players: Prop<u32>,
    /// Signal or accent lamps.
    #[prop(default)]
    pub variant: Prop<ReadyCheckVariant>,
}

/// The looks of [`ReadyCheck`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReadyCheckVariant {
    /// Signal lamps.
    #[default]
    Signal,
    /// Accent lamps.
    Accent,
}

/// What a [`ReadyCheck`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReadyCheckEvent {
    /// Accepted.
    Accept,
    /// Declined.
    Decline,
}

/// a match is found: a ring running out the seconds to answer, how many have accepted as lamps, and keys to accept or decline.
#[component]
pub fn ReadyCheck(props: ReadyCheckProps, cx: Scope<ReadyCheckEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::RC_TITLE()).variant(PanelVariant::Ink)
                .child(
                    progress_ring().label(copy::RC_LEFT()).size(Size::Large)
                        .value(Prop::bind(move || { let t = props.total.get(); if t <= 0.0 { 0.0 } else { (props.left.get() / t * 100.0).clamp(0.0, 100.0) } }))
                        .format(Prop::bind(move || SharedString::from(copy::RC_SECONDS().replace("{s}", &format!("{:.0}", props.left.get().ceil())))))
                )
                .child(
                    page_indicator_leds().label(copy::RC_ACCEPTED()).total(props.players).value(Prop::bind(move || props.accepted.get().saturating_sub(1)))
                        .variant(Prop::bind(move || match props.variant.get() { ReadyCheckVariant::Signal => PageIndicatorLedsVariant::Signal, ReadyCheckVariant::Accent => PageIndicatorLedsVariant::Accent }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::RC_DECLINE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ReadyCheckEvent::Decline))
                        )
                        .child(
                            button().label(copy::RC_ACCEPT()).variant(ButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(ReadyCheckEvent::Accept))
                        )
                )
        })
    })
}
