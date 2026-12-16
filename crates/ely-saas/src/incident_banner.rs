//! 1151 IncidentBanner: an outage in progress, across the top: what is affected, a lamp, how long ago it began, a key to the status page and a key to hide it. (compose ffc44666)

use ely_nsh_base::{BannerVariant, LedIndicatorVariant, RelativeTimeVariant, Size, StackVariant, banner, led_indicator, relative_time, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IncidentBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IncidentBannerProps {
    /// What is affected.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// When it began, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub since: Prop<f64>,
    /// Information or a warning.
    #[prop(default)]
    pub variant: Prop<IncidentBannerVariant>,
}

/// The looks of [`IncidentBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IncidentBannerVariant {
    /// Information.
    #[default]
    Info,
    /// A warning.
    Warning,
}

/// What a [`IncidentBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncidentBannerEvent {
    /// The status page was asked for.
    View,
    /// The banner was hidden.
    Dismiss,
}

/// an outage in progress, across the top: what is affected, a lamp, how long ago it began, a key to the status page and a key to hide it.
#[component]
pub fn IncidentBanner(props: IncidentBannerProps, cx: Scope<IncidentBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let hidden = signal(false);
            let bar = dynamic(move || if hidden.get() { stack().variant(StackVariant::Row).into_element() } else { stack().variant(StackVariant::Column)
                .child(banner().message(props.message.get()).action(copy::IN_VIEW()).dismiss(copy::IN_DISMISS())
                    .variant(match props.variant.get() { IncidentBannerVariant::Info => BannerVariant::Info, IncidentBannerVariant::Warning => BannerVariant::Warning })
                    .on_action(move || cx.emit(IncidentBannerEvent::View)).on_dismiss(move || { hidden.set(true); cx.emit(IncidentBannerEvent::Dismiss) }))
                .child(stack().variant(StackVariant::Row)
                    .child(led_indicator().label(copy::IN_LIVE()).lit(true).on(copy::IN_ON()).off(copy::IN_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Small))
                    .child(relative_time().time(props.since.get()).label(copy::IN_SINCE()).units(split(copy::IN_UNITS())).variant(RelativeTimeVariant::Inline)))
                .into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    bar
                )
        })
    })
}
