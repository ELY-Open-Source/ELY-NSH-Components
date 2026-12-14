//! 2262 AlarmBanner: the alarm banner across the top: a lamp lit while alarms stand, the newest alarm's message, how many stand, and keys to acknowledge or silence. (compose 0b56c0d9)

use ely_nsh_base::{BannerVariant, LedIndicatorVariant, StackVariant, banner, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlarmBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlarmBannerProps {
    /// The newest alarm.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// Alarms standing.
    #[prop(default)]
    pub count: Prop<u32>,
    /// Info or warning.
    #[prop(default)]
    pub variant: Prop<AlarmBannerVariant>,
}

/// The looks of [`AlarmBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlarmBannerVariant {
    /// Warning.
    #[default]
    Warning,
    /// Info.
    Info,
}

/// What a [`AlarmBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlarmBannerEvent {
    /// The alarm was acknowledged.
    Acknowledge,
    /// The horn was silenced.
    Silence,
}

/// the alarm banner across the top: a lamp lit while alarms stand, the newest alarm's message, how many stand, and keys to acknowledge or silence.
#[component]
pub fn AlarmBanner(props: AlarmBannerProps, cx: Scope<AlarmBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(copy::AN_LAMP()).lit(Prop::bind(move || props.count.get() > 0)).on(copy::AN_STANDING()).off(copy::AN_CLEAR()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    banner().message(Prop::bind(move || SharedString::from(copy::AN_MESSAGE().replace("{n}", &props.count.get().to_string()).replace("{message}", &props.message.get())))).action(copy::AN_ACK()).dismiss(copy::AN_SILENCE())
                        .variant(Prop::bind(move || match props.variant.get() { AlarmBannerVariant::Warning => BannerVariant::Warning, AlarmBannerVariant::Info => BannerVariant::Info }))
                        .on_action(move || cx.emit(AlarmBannerEvent::Acknowledge)).on_dismiss(move || cx.emit(AlarmBannerEvent::Silence))
                )
        })
    })
}
