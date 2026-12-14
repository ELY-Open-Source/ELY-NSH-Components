//! 0668 PromoBanner: a promotion across the top: its message and key, the time left counted inline, closed for the visit with a cross. (compose bb3b4726)

use ely_nsh_base::{BannerVariant, CountdownVariant, Size, StackVariant, banner, countdown, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PromoBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PromoBannerProps {
    /// The promotion.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// The key's label.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// When it ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// An info or warning banner.
    #[prop(default)]
    pub variant: Prop<PromoBannerVariant>,
}

/// The looks of [`PromoBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PromoBannerVariant {
    /// An info banner.
    #[default]
    Info,
    /// A warning banner.
    Warning,
}

/// What a [`PromoBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PromoBannerEvent {
    /// The promotion's key was pressed.
    Action,
    /// The banner was closed.
    Dismiss,
}

/// a promotion across the top: its message and key, the time left counted inline, closed for the visit with a cross.
#[component]
pub fn PromoBanner(props: PromoBannerProps, cx: Scope<PromoBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shut = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let bar = dynamic(move || if shut.get() { stack().into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(banner().message(props.message.get()).action(props.action.get()).dismiss(copy::PB_DISMISS())
                        .variant(match props.variant.get() { PromoBannerVariant::Info => BannerVariant::Info, PromoBannerVariant::Warning => BannerVariant::Warning })
                        .on_action(move || cx.emit(PromoBannerEvent::Action)).on_dismiss(move || { shut.set(true); cx.emit(PromoBannerEvent::Dismiss) }))
                    .child(countdown().label(copy::PB_LEFT()).target(props.ends.get()).units(split(copy::PB_UNITS())).done(copy::PB_OVER()).variant(CountdownVariant::Inline).size(Size::Small))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(bar)
        })
    })
}
