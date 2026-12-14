//! 1726 SubscriptionFeatures: features bought by subscription, each with its price and whether it is on, on trial or off, and a key to subscribe. (compose eaaaed5c)

use ely_nsh_base::{PanelVariant, Size, StackVariant, TagVariant, button, label, panel, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubscriptionFeatures`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubscriptionFeaturesProps {
    /// The features.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// Each feature's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// Each feature: 0 off, 1 trial, 2 on.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Outline or ink tags.
    #[prop(default)]
    pub variant: Prop<SubscriptionFeaturesVariant>,
}

/// The looks of [`SubscriptionFeatures`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubscriptionFeaturesVariant {
    /// Outline tags.
    #[default]
    Outline,
    /// Ink tags.
    Ink,
}

/// What a [`SubscriptionFeatures`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubscriptionFeaturesEvent {
    /// Subscribe was pressed.
    #[args(feature)]
    Subscribe(u32),
}

/// features bought by subscription, each with its price and whether it is on, on trial or off, and a key to subscribe.
#[component]
pub fn SubscriptionFeatures(props: SubscriptionFeaturesProps, cx: Scope<SubscriptionFeaturesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || {
              let words = ely_nsh_base::copy::parts(copy::SF_STATES()).into_iter().collect::<Vec<_>>();
              let look = match props.variant.get() { SubscriptionFeaturesVariant::Outline => TagVariant::Outline, SubscriptionFeaturesVariant::Ink => TagVariant::Ink };
              let prices = props.prices.get();
              let states = props.states.get();
              stack().variant(StackVariant::Column).children(props.features.get().into_iter().enumerate().map(move |(i, f)| {
                let state = states.get(i).copied().unwrap_or(0);
                stack().variant(StackVariant::Row)
                  .child(label().text(f).note(prices.get(i).cloned().unwrap_or_default()))
                  .child(tag().label(words[(state as usize).min(2)].clone()).variant(look).size(Size::Small))
                  .child(button().label(copy::SF_SUBSCRIBE()).size(Size::Small).disabled(state == 2).on_press(move || cx.emit(SubscriptionFeaturesEvent::Subscribe(i as u32))))
                  .into_element()
              }).collect::<Vec<_>>())
            });
            panel().title(copy::SF_TITLE()).variant(PanelVariant::Inset)
                .child(
                    rows
                )
        })
    })
}
