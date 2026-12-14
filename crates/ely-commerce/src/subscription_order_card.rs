//! 0663 SubscriptionOrderCard: a repeat order: what comes and when next, how often picked on a segment, and keys to skip the next one or pause the lot. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CardVariant, Size, StackVariant, button, card, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubscriptionOrderCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubscriptionOrderCardProps {
    /// What is delivered.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// When the next delivery is.
    #[prop(default)]
    pub next: Prop<SharedString>,
    /// How often, from the offered intervals.
    #[prop(default)]
    pub frequency: Prop<u32>,
    /// An outlined or railed card.
    #[prop(default)]
    pub variant: Prop<SubscriptionOrderCardVariant>,
}

/// The looks of [`SubscriptionOrderCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubscriptionOrderCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A railed card.
    Rail,
}

/// What a [`SubscriptionOrderCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubscriptionOrderCardEvent {
    /// How often was changed.
    #[args(interval)]
    Frequency(u32),
    /// The next delivery was skipped.
    Skip,
    /// The subscription was paused.
    Pause,
}

/// a repeat order: what comes and when next, how often picked on a segment, and keys to skip the next one or pause the lot.
#[component]
pub fn SubscriptionOrderCard(props: SubscriptionOrderCardProps, cx: Scope<SubscriptionOrderCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let every = signal(0u32);
            effect(move || every.set(props.frequency.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.product).meta(Prop::bind(move || SharedString::from(copy::SO_NEXT().replace("{when}", &props.next.get()))))
                .variant(Prop::bind(move || match props.variant.get() { SubscriptionOrderCardVariant::Outline => CardVariant::Outline, SubscriptionOrderCardVariant::Rail => CardVariant::Rail }))
                .child(
                    segmented_control().label(copy::SO_EVERY()).items(split(copy::SO_INTERVALS())).value(Prop::bind(move || every.get())).size(Size::Small)
                        .on_change(move |i: &u32| { every.set(*i); cx.emit(SubscriptionOrderCardEvent::Frequency(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::SO_SKIP()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(SubscriptionOrderCardEvent::Skip))
                        )
                        .child(
                            button().label(copy::SO_PAUSE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(SubscriptionOrderCardEvent::Pause))
                        )
                )
        })
    })
}
