//! 1455 RecordTimer: the recording clock: the time running, a REC lamp while recording, and the time left on the card. (compose dd463052)

use ely_nsh_base::{ClockDisplayVariant, LedIndicatorVariant, Size, StackVariant, TextVariant, clock_display, led_indicator, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecordTimer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecordTimerProps {
    /// The take's time so far.
    #[prop(default)]
    pub seconds: Prop<u32>,
    /// The time left on the card, as shown.
    #[prop(default)]
    pub left: Prop<SharedString>,
    /// It records.
    #[prop(default)]
    pub running: Prop<bool>,
    /// LED or LCD clock.
    #[prop(default)]
    pub variant: Prop<RecordTimerVariant>,
}

/// The looks of [`RecordTimer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecordTimerVariant {
    /// An LED clock.
    #[default]
    Led,
    /// An LCD clock.
    Lcd,
}

/// What a [`RecordTimer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecordTimerEvent {
    /// The clock's hour mode changed.
    #[args(mode)]
    Mode(u32),
}

/// the recording clock: the time running, a REC lamp while recording, and the time left on the card.
#[component]
pub fn RecordTimer(props: RecordTimerProps, cx: Scope<RecordTimerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(copy::RC_REC()).lit(props.running).on(copy::RC_ON()).off(copy::RC_OFF()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    clock_display().label(copy::RC_CLOCK()).value(props.seconds).modes(split(copy::RC_MODES())).labels(split(copy::RC_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RecordTimerVariant::Led => ClockDisplayVariant::Led, RecordTimerVariant::Lcd => ClockDisplayVariant::Lcd }))
                        .on_mode(move |i: &u32| cx.emit(RecordTimerEvent::Mode(*i)))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::RC_LEFT().replace("{left}", &props.left.get()))))
                )
        })
    })
}
