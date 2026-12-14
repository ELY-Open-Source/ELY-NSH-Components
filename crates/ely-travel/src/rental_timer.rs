//! 1770 RentalTimer: how long the ride has run, in minutes and seconds on a segment readout, a lamp for riding or paused, a pause key and a key held to end. (compose f117ead0)

use ely_nsh_base::{HoldButtonVariant, LedIndicatorVariant, SegmentDisplayVariant, Size, StackVariant, ToggleButtonVariant, hold_button, led_indicator, segment_display, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RentalTimer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RentalTimerProps {
    /// Seconds ridden.
    #[prop(default)]
    pub elapsed: Prop<u32>,
    /// The ride is running.
    #[prop(default)]
    pub running: Prop<bool>,
    /// A lit or LCD readout.
    #[prop(default)]
    pub variant: Prop<RentalTimerVariant>,
}

/// The looks of [`RentalTimer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RentalTimerVariant {
    /// A lit readout.
    #[default]
    Led,
    /// An LCD readout.
    Lcd,
}

/// What a [`RentalTimer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RentalTimerEvent {
    /// Pause was switched.
    #[args(paused)]
    Pause(bool),
    /// End was held.
    End,
}

/// how long the ride has run, in minutes and seconds on a segment readout, a lamp for riding or paused, a pause key and a key held to end.
#[component]
pub fn RentalTimer(props: RentalTimerProps, cx: Scope<RentalTimerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    segment_display().label(copy::RT_TIME()).value(Prop::bind(move || { let s = props.elapsed.get(); SharedString::from(format!("{:02}:{:02}", s / 60, s % 60)) })).places(5u32).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { RentalTimerVariant::Led => SegmentDisplayVariant::Led, RentalTimerVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::RT_STATE()).lit(props.running).on(copy::RT_RIDING()).off(copy::RT_PAUSED()).variant(LedIndicatorVariant::Accent)
                        )
                        .child(
                            toggle_button().label(copy::RT_PAUSE()).pressed(Prop::bind(move || !props.running.get())).variant(ToggleButtonVariant::Ink).on_change(move |v: &bool| cx.emit(RentalTimerEvent::Pause(*v)))
                        )
                )
                .child(
                    hold_button().label(copy::RT_END()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(RentalTimerEvent::End))
                )
        })
    })
}
