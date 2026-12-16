//! 0827 CopayEstimator: what a service will cost the patient: a service picked, the part that falls on the deductible still left, the coinsurance share on the rest, and the total. (compose 7c58d73b)

use ely_nsh_base::{RadioGroupVariant, Size, StackVariant, number_display, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CopayEstimator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CopayEstimatorProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// Each service's price.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The deductible still left this year.
    #[prop(default)]
    pub remaining: Prop<f64>,
    /// The coinsurance percentage after the deductible.
    #[prop(default)]
    pub share: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Service rows or cards.
    #[prop(default)]
    pub variant: Prop<CopayEstimatorVariant>,
}

/// The looks of [`CopayEstimator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CopayEstimatorVariant {
    /// Service rows.
    #[default]
    List,
    /// Service cards.
    Card,
}

/// What a [`CopayEstimator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CopayEstimatorEvent {
    /// A service was picked.
    #[args(service)]
    Pick(u32),
}

/// what a service will cost the patient: a service picked, the part that falls on the deductible still left, the coinsurance share on the rest, and the total.
#[component]
pub fn CopayEstimator(props: CopayEstimatorProps, cx: Scope<CopayEstimatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            let price = move || props.prices.with(|p| p.get(pick.get() as usize).copied().unwrap_or(0.0));
            let deductible = move || price().min(props.remaining.get().max(0.0));
            let coins = move || (price() - deductible()) * props.share.get() / 100.0;
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::CE_SERVICE()).items(props.services).value(Prop::bind(move || pick.get())).on_change(move |i: &u32| { pick.set(*i); cx.emit(CopayEstimatorEvent::Pick(*i)) })
                        .variant(Prop::bind(move || match props.variant.get() { CopayEstimatorVariant::List => RadioGroupVariant::List, CopayEstimatorVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::CE_DEDUCTIBLE()).value(Prop::bind(deductible)).decimals(2).unit(props.currency)
                        )
                        .child(
                            number_display().label(copy::CE_COINSURANCE()).value(Prop::bind(coins)).decimals(2).unit(props.currency)
                        )
                )
                .child(
                    number_display().label(copy::CE_TOTAL()).value(Prop::bind(move || deductible() + coins())).decimals(2).unit(props.currency).size(Size::Large)
                )
        })
    })
}
