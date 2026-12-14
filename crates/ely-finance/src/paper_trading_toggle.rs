//! 0396 PaperTradingToggle: a rocker between paper and live trading; going live raises a warning banner and lights the live badge. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, BannerVariant, RockerSwitchVariant, Size, StackVariant, badge, banner, rocker_switch, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PaperTradingToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PaperTradingToggleProps {
    /// Live while true.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Accent or ink rocker.
    #[prop(default)]
    pub variant: Prop<PaperTradingToggleVariant>,
    /// The rocker's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PaperTradingToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaperTradingToggleVariant {
    /// An accent rocker.
    #[default]
    Accent,
    /// An ink rocker.
    Ink,
}

/// What a [`PaperTradingToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaperTradingToggleEvent {
    /// Switched; true is live.
    #[args(live)]
    Change(bool),
}

/// a rocker between paper and live trading; going live raises a warning banner and lights the live badge.
#[component]
pub fn PaperTradingToggle(props: PaperTradingToggleProps, cx: Scope<PaperTradingToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let live = signal(false);
            effect(move || live.set(props.checked.get()));
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            rocker_switch().label(copy::PP_TITLE()).on(copy::PP_LIVE()).off(copy::PP_PAPER()).checked(Prop::bind(move || live.get())).size(props.size)
                                .variant(Prop::bind(move || match props.variant.get() { PaperTradingToggleVariant::Accent => RockerSwitchVariant::Accent, PaperTradingToggleVariant::Ink => RockerSwitchVariant::Ink }))
                                .on_change(move |on: &bool| { live.set(*on); cx.emit(PaperTradingToggleEvent::Change(*on)); })
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(if live.get() { copy::PP_LIVE() } else { copy::PP_PAPER() }))).variant(Prop::bind(move || if live.get() { BadgeVariant::Live } else { BadgeVariant::Outline })).size(props.size)
                        )
                )
                .child(
                    banner().message(Prop::bind(move || SharedString::from(if live.get() { copy::PP_WARNING() } else { copy::PP_SAFE() }))).variant(Prop::bind(move || if live.get() { BannerVariant::Warning } else { BannerVariant::Info }))
                )
        })
    })
}
