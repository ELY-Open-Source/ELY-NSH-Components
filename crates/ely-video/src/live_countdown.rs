//! 1497 LiveCountdown: the count down to going live: the show's title, the time left, and a key to start now. (compose 72cadf7e)

use ely_base::{ButtonVariant, CountdownVariant, HeadingVariant, Size, StackVariant, button, countdown, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LiveCountdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LiveCountdownProps {
    /// The show.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When it goes live, in milliseconds since 1970.
    #[prop(default)]
    pub target: Prop<f64>,
    /// Segments or inline.
    #[prop(default)]
    pub variant: Prop<LiveCountdownVariant>,
}

/// The looks of [`LiveCountdown`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LiveCountdownVariant {
    /// Segments.
    #[default]
    Segments,
    /// Inline.
    Inline,
}

/// What a [`LiveCountdown`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LiveCountdownEvent {
    /// Start now was pressed.
    Start,
}

/// the count down to going live: the show's title, the time left, and a key to start now.
#[component]
pub fn LiveCountdown(props: LiveCountdownProps, cx: Scope<LiveCountdownEvent>) -> impl IntoElement {
    let split = |s: &'static str| s.split(" | ").map(SharedString::from).collect::<Vec<_>>();
    stack().variant(StackVariant::Column)
        .child(
            heading().text(props.title).variant(HeadingVariant::Title)
        )
        .child(
            countdown().label(copy::CD_LABEL).target(props.target).units(split(copy::CD_UNITS)).done(copy::CD_DONE)
                .variant(Prop::bind(move || match props.variant.get() { LiveCountdownVariant::Segments => CountdownVariant::Segments, LiveCountdownVariant::Inline => CountdownVariant::Inline }))
        )
        .child(
            button().label(copy::CD_START).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(LiveCountdownEvent::Start))
        )
}
