//! 0488 LowBalanceBanner: a banner once the balance falls under the alert line, a celled bar of how close it sits, a transfer one press away. (compose e926d1c2)

use ely_nsh_base::{BannerVariant, ProgressBarVariant, Size, StackVariant, banner, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LowBalanceBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LowBalanceBannerProps {
    /// The balance.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// The alert line.
    #[prop(default)]
    pub threshold: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Warning or note.
    #[prop(default)]
    pub variant: Prop<LowBalanceBannerVariant>,
}

/// The looks of [`LowBalanceBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LowBalanceBannerVariant {
    /// A warning banner.
    #[default]
    Warning,
    /// A note banner.
    Info,
}

/// What a [`LowBalanceBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LowBalanceBannerEvent {
    /// A transfer was asked for.
    Transfer,
    /// The banner was closed.
    Dismiss,
}

/// a banner once the balance falls under the alert line, a celled bar of how close it sits, a transfer one press away.
#[component]
pub fn LowBalanceBanner(props: LowBalanceBannerProps, cx: Scope<LowBalanceBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let closed = signal(false);
            let money = move |v: f64| format!("{v:.2} {}", props.currency.get());
            let shown = dynamic(move || if closed.get() || props.balance.get() >= props.threshold.get() { stack().variant(StackVariant::Plain).into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(banner().message(copy::LB_MESSAGE().replace("{balance}", &money(props.balance.get())).replace("{threshold}", &money(props.threshold.get())))
                        .action(copy::LB_TRANSFER()).dismiss(copy::LB_DISMISS())
                        .variant(match props.variant.get() { LowBalanceBannerVariant::Warning => BannerVariant::Warning, LowBalanceBannerVariant::Info => BannerVariant::Info })
                        .on_action(move || cx.emit(LowBalanceBannerEvent::Transfer))
                        .on_dismiss(move || { closed.set(true); cx.emit(LowBalanceBannerEvent::Dismiss) }))
                    .child(progress_bar().label(copy::LB_LEVEL()).format("").variant(ProgressBarVariant::Cells).size(Size::Small)
                        .value(if props.threshold.get() > 0.0 { (props.balance.get() / props.threshold.get() * 100.0).clamp(0.0, 100.0) } else { 0.0 }))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(shown)
        })
    })
}
