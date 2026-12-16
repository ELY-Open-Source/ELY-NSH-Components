//! 0978 ExamTimer: the clock on a timed test: the time left in keycaps, the share of time used on a lamp bar, a warning once five minutes remain, and a note that the test hands itself in at zero. (compose 06b0671c)

use ely_nsh_base::{BannerVariant, CountdownVariant, LedBarVariant, StackVariant, banner, countdown, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExamTimer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExamTimerProps {
    /// When the test began, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub starts: Prop<f64>,
    /// When it closes, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// Keycaps or one line.
    #[prop(default)]
    pub variant: Prop<ExamTimerVariant>,
}

/// The looks of [`ExamTimer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExamTimerVariant {
    /// Keycaps.
    #[default]
    Segments,
    /// One line.
    Inline,
}

/// What a [`ExamTimer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExamTimerEvent {
    /// Five minutes remain.
    Warn,
    /// Time ran out.
    TimeUp,
}

/// the clock on a timed test: the time left in keycaps, the share of time used on a lamp bar, a warning once five minutes remain, and a note that the test hands itself in at zero.
#[component]
pub fn ExamTimer(props: ExamTimerProps, cx: Scope<ExamTimerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let now = signal(nsh_core::time::unix_ms());
            set_interval(std::time::Duration::from_millis(ely_nsh_base::tokens::motion::TICK as u64), move || now.set(nsh_core::time::unix_ms()));
            let left = move || (props.ends.get() - now.get()).max(0.0);
            let used = move || { let span = (props.ends.get() - props.starts.get()).max(1.0); (1.0 - left() / span).clamp(0.0, 1.0) as f32 };
            let warned = signal(false);
            let over = signal(false);
            effect(move || { let l = left(); if l <= 300_000.0 && l > 0.0 && !warned.get() { warned.set(true); cx.emit(ExamTimerEvent::Warn) } if l <= 0.0 && props.ends.get() > 0.0 && !over.get() { over.set(true); cx.emit(ExamTimerEvent::TimeUp) } });
            stack().variant(StackVariant::Column)
                .child(
                    countdown().label(copy::ET_LEFT()).target(props.ends).units(split(copy::ET_UNITS())).done(copy::ET_OVER())
                        .variant(Prop::bind(move || match props.variant.get() { ExamTimerVariant::Segments => CountdownVariant::Segments, ExamTimerVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    led_bar().label(copy::ET_USED()).value(Prop::bind(used)).readout(copy::ET_READOUT()).segments(12).variant(LedBarVariant::Block)
                )
                .child(
                    banner().message(Prop::bind(move || SharedString::from(if left() <= 300_000.0 { copy::ET_WARNING() } else { copy::ET_NOTE() }))).variant(Prop::bind(move || if left() <= 300_000.0 { BannerVariant::Warning } else { BannerVariant::Info }))
                )
        })
    })
}
