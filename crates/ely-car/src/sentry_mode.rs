//! 1688 SentryMode: sentry mode: a power key, a lamp while it records, and the events it caught on a rail. (compose eaaaed5c)

use ely_nsh_base::{LedIndicatorVariant, StackVariant, TimelineVariant, led_indicator, power_toggle, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SentryMode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SentryModeProps {
    /// Sentry mode is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// What it caught, oldest first.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each was caught.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A rail or ledger.
    #[prop(default)]
    pub variant: Prop<SentryModeVariant>,
}

/// The looks of [`SentryMode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SentryModeVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`SentryMode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SentryModeEvent {
    /// Sentry mode was switched.
    #[args(on)]
    Change(bool),
    /// A caught event was pressed.
    #[args(event)]
    Pick(u32),
}

/// sentry mode: a power key, a lamp while it records, and the events it caught on a rail.
#[component]
pub fn SentryMode(props: SentryModeProps, cx: Scope<SentryModeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            power_toggle().label(copy::SN_LABEL()).on(copy::SN_ON()).off(copy::SN_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(SentryModeEvent::Change(*v)))
                        )
                        .child(
                            led_indicator().label(copy::SN_REC()).lit(props.checked).on(copy::SN_RECORDING()).off(copy::SN_IDLE()).variant(LedIndicatorVariant::Accent)
                        )
                )
                .child(
                    timeline().label(copy::SN_CAUGHT()).events(props.events).times(props.times).now(copy::SN_LATEST()).current(Prop::bind(move || props.events.with(|e| e.len().saturating_sub(1) as u32)))
                        .variant(Prop::bind(move || match props.variant.get() { SentryModeVariant::Rail => TimelineVariant::Rail, SentryModeVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(SentryModeEvent::Pick(*i)))
                )
        })
    })
}
