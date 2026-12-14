//! 1649 RerouteBanner: a banner when a faster route turns up, with the minutes it saves, a key to take it and a close key. (compose eaaaed5c)

use ely_nsh_base::{BannerVariant, banner};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RerouteBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RerouteBannerProps {
    /// The minutes the new route saves.
    #[prop(default)]
    pub minutes: Prop<u32>,
    /// An info or warning banner.
    #[prop(default)]
    pub variant: Prop<RerouteBannerVariant>,
}

/// The looks of [`RerouteBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RerouteBannerVariant {
    /// Info.
    #[default]
    Info,
    /// Warning.
    Warning,
}

/// What a [`RerouteBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RerouteBannerEvent {
    /// Take it was pressed.
    Take,
    /// The banner was closed.
    Dismiss,
}

/// a banner when a faster route turns up, with the minutes it saves, a key to take it and a close key.
#[component]
pub fn RerouteBanner(props: RerouteBannerProps, cx: Scope<RerouteBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            banner().message(Prop::bind(move || SharedString::from(copy::RB_MESSAGE().replace("{n}", &props.minutes.get().to_string())))).action(copy::RB_TAKE()).dismiss(copy::RB_DISMISS())
                .variant(Prop::bind(move || match props.variant.get() { RerouteBannerVariant::Info => BannerVariant::Info, RerouteBannerVariant::Warning => BannerVariant::Warning }))
                .on_action(move || cx.emit(RerouteBannerEvent::Take)).on_dismiss(move || cx.emit(RerouteBannerEvent::Dismiss))
        })
    })
}
