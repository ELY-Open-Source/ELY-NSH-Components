//! 2237 ChangeoverTimer: timing a changeover: minutes and seconds gone on segments against the target, the changeover steps with the current one, and keys to run, stop and go to the next step. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, CaptionVariant, SegmentDisplayVariant, Size, StackVariant, button, caption, segment_display, stack, step_indicator, transport_key};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChangeoverTimer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChangeoverTimerProps {
    /// Seconds gone.
    #[prop(default)]
    pub elapsed: Prop<u32>,
    /// The target, in seconds.
    #[prop(default)]
    pub target: Prop<u32>,
    /// Each changeover step.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// The current step.
    #[prop(default)]
    pub step: Prop<u32>,
    /// Whether the clock runs.
    #[prop(default)]
    pub running: Prop<bool>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<ChangeoverTimerVariant>,
}

/// The looks of [`ChangeoverTimer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChangeoverTimerVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// What a [`ChangeoverTimer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChangeoverTimerEvent {
    /// The clock was started.
    Start,
    /// The clock was stopped.
    Stop,
    /// The next step was asked for.
    Next,
}

/// timing a changeover: minutes and seconds gone on segments against the target, the changeover steps with the current one, and keys to run, stop and go to the next step.
#[component]
pub fn ChangeoverTimer(props: ChangeoverTimerProps, cx: Scope<ChangeoverTimerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let clock = |s: u32| SharedString::from(format!("{}:{:02}", s / 60, s % 60));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::CO_GONE()).value(Prop::bind(move || clock(props.elapsed.get()))).places(5u32).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { ChangeoverTimerVariant::Led => SegmentDisplayVariant::Led, ChangeoverTimerVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::CO_TARGET().replace("{time}", &clock(props.target.get())))))
                        )
                )
                .child(
                    step_indicator().items(props.steps).value(props.step).step_label(copy::CO_STEP()).complete(copy::CO_COMPLETE()).current(copy::CO_CURRENT()).upcoming(copy::CO_UPCOMING()).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            transport_key().labels(split(copy::CO_KEYS())).playing(props.running).size(Size::Small)
                                .on_play(move || cx.emit(ChangeoverTimerEvent::Start)).on_stop(move || cx.emit(ChangeoverTimerEvent::Stop))
                        )
                        .child(
                            button().label(copy::CO_NEXT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ChangeoverTimerEvent::Next))
                        )
                )
        })
    })
}
