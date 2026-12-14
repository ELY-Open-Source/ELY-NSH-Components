//! 0862 ClinicalAlertBanner: a clinical decision alert across the chart: what was found and why it matters at its severity, a key to review, and an override that asks once before it goes. (compose 3d84b62d)

use ely_nsh_base::{AlertVariant, BannerVariant, InlineConfirmVariant, Size, StackVariant, alert, banner, inline_confirm, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClinicalAlertBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClinicalAlertBannerProps {
    /// What was found.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Why it matters.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// 0 info, 1 caution, 2 critical.
    #[prop(default)]
    pub severity: Prop<u32>,
    /// A block alert or a thin banner.
    #[prop(default)]
    pub variant: Prop<ClinicalAlertBannerVariant>,
}

/// The looks of [`ClinicalAlertBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClinicalAlertBannerVariant {
    /// A block alert.
    #[default]
    Block,
    /// A thin banner.
    Strip,
}

/// What a [`ClinicalAlertBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClinicalAlertBannerEvent {
    /// Review was asked for.
    Review,
    /// The alert was overridden.
    Override,
}

/// a clinical decision alert across the chart: what was found and why it matters at its severity, a key to review, and an override that asks once before it goes.
#[component]
pub fn ClinicalAlertBanner(props: ClinicalAlertBannerProps, cx: Scope<ClinicalAlertBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = dynamic(move || match props.variant.get() {
                ClinicalAlertBannerVariant::Block => alert().title(props.title.get()).body(props.body.get()).action(copy::CA_REVIEW())
                    .variant(match props.severity.get() { 0 => AlertVariant::Info, 1 => AlertVariant::Warning, _ => AlertVariant::Danger })
                    .on_action(move || cx.emit(ClinicalAlertBannerEvent::Review)).into_element(),
                ClinicalAlertBannerVariant::Strip => banner().message(SharedString::from(format!("{} · {}", props.title.get(), props.body.get()))).action(copy::CA_REVIEW())
                    .variant(if props.severity.get() == 0 { BannerVariant::Info } else { BannerVariant::Warning })
                    .on_action(move || cx.emit(ClinicalAlertBannerEvent::Review)).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    shown
                )
                .child(
                    inline_confirm().action(copy::CA_OVERRIDE()).prompt(copy::CA_PROMPT()).confirm(copy::CA_CONFIRM()).cancel(copy::CA_CANCEL()).done(copy::CA_DONE()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                        .on_confirm(move || cx.emit(ClinicalAlertBannerEvent::Override))
                )
        })
    })
}
