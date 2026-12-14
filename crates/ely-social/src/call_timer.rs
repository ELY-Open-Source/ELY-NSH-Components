//! 1922 CallTimer: how long a call has run, in segment digits beside a lamp that lights once the call connects. (compose 514165b9)

use ely_nsh_base::{LedIndicatorVariant, SegmentDisplayVariant, Size, StackVariant, led_indicator, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CallTimer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CallTimerProps {
    /// How long the call has run.
    #[prop(default)]
    pub seconds: Prop<u32>,
    /// The call is connected.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<CallTimerVariant>,
    /// The digit size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CallTimer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CallTimerVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// how long a call has run, in segment digits beside a lamp that lights once the call connects.
#[component]
pub fn CallTimer(props: CallTimerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(copy::TI_LINK()).lit(props.connected).on(copy::TI_ON()).off(copy::TI_OFF()).variant(LedIndicatorVariant::Accent).size(props.size)
                )
                .child(
                    segment_display().label(copy::TI_LABEL()).size(props.size)
                        .value(Prop::bind(move || { let s = props.seconds.get(); SharedString::from(if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }) }))
                        .variant(Prop::bind(move || match props.variant.get() { CallTimerVariant::Led => SegmentDisplayVariant::Led, CallTimerVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
        })
    })
}
