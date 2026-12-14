//! 1965 BreakingNewsBar: a band across the top for breaking news: a live badge, the headline, when it broke, a read key and a dismiss key. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, BannerVariant, CaptionVariant, Size, StackVariant, badge, banner, caption, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BreakingNewsBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BreakingNewsBarProps {
    /// What broke.
    #[prop(default)]
    pub headline: Prop<SharedString>,
    /// When it broke.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// A warning or info band.
    #[prop(default)]
    pub variant: Prop<BreakingNewsBarVariant>,
}

/// The looks of [`BreakingNewsBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BreakingNewsBarVariant {
    /// A warning band.
    #[default]
    Warning,
    /// An info band.
    Info,
}

/// What a [`BreakingNewsBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreakingNewsBarEvent {
    /// The read key was pressed.
    Read,
    /// The band was dismissed.
    Dismiss,
}

/// a band across the top for breaking news: a live badge, the headline, when it broke, a read key and a dismiss key.
#[component]
pub fn BreakingNewsBar(props: BreakingNewsBarProps, cx: Scope<BreakingNewsBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = signal(true);
            let band = dynamic(move || if shown.get() {
              stack().variant(StackVariant::Column)
                .child(stack().variant(StackVariant::Row)
                  .child(badge().label(copy::BN_LIVE()).announce(copy::BN_LIVE()).variant(BadgeVariant::Live).size(Size::Small))
                  .child(caption().text(props.time.get()).variant(CaptionVariant::Note)))
                .child(banner().message(props.headline.get()).action(copy::BN_READ()).dismiss(copy::BN_DISMISS())
                  .variant(match props.variant.get() { BreakingNewsBarVariant::Warning => BannerVariant::Warning, BreakingNewsBarVariant::Info => BannerVariant::Info })
                  .on_action(move || cx.emit(BreakingNewsBarEvent::Read))
                  .on_dismiss(move || { shown.set(false); cx.emit(BreakingNewsBarEvent::Dismiss) })).into_element()
            } else { stack().variant(StackVariant::Column).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    band
                )
        })
    })
}
