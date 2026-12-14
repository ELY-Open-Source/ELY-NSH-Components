//! 0466 SubscriptionTierCard: market data plans: monthly or yearly billing, each tier with its price and what it includes, the chosen one subscribed. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, PanelVariant, RadioGroupVariant, Size, button, panel, radio_group, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubscriptionTierCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubscriptionTierCardProps {
    /// Per billing period, the price per tier.
    #[prop(default)]
    pub prices: Prop<Vec<Vec<SharedString>>>,
    /// The tier chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<SubscriptionTierCardVariant>,
}

/// The looks of [`SubscriptionTierCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubscriptionTierCardVariant {
    /// One card per tier.
    #[default]
    Card,
    /// A plain list.
    List,
}

/// What a [`SubscriptionTierCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubscriptionTierCardEvent {
    /// The tier was subscribed.
    #[args(tier, billing)]
    Subscribe(u32, u32),
}

/// market data plans: monthly or yearly billing, each tier with its price and what it includes, the chosen one subscribed.
#[component]
pub fn SubscriptionTierCard(props: SubscriptionTierCardProps, cx: Scope<SubscriptionTierCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let billing = signal(0u32);
            let tier = signal(0u32);
            effect(move || tier.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::SU_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::SU_BILLING()).items(split(copy::SU_BILLINGS())).value(Prop::bind(move || billing.get())).size(Size::Small).on_change(move |i: &u32| billing.set(*i))
                )
                .child(
                    radio_group().label(copy::SU_TIERS()).items(split(copy::SU_TIER_NAMES())).hints(split(copy::SU_INCLUDES())).value(Prop::bind(move || tier.get()))
                        .meta(Prop::bind(move || props.prices.with(|p| p.get(billing.get() as usize).cloned().unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { SubscriptionTierCardVariant::Card => RadioGroupVariant::Card, SubscriptionTierCardVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| tier.set(*i))
                )
                .child(
                    button().label(copy::SU_SUBSCRIBE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SubscriptionTierCardEvent::Subscribe(tier.get(), billing.get())))
                )
        })
    })
}
