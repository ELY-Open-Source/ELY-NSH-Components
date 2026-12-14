//! 0423 PriceTargetRange: the analysts' low, mean and high targets on one rail with today's price riding it, the implied upside on a readout. (compose b5d59089)

use ely_nsh_base::{NumberDisplayVariant, NumberRange, Size, SliderVariant, StackVariant, number_display, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PriceTargetRange`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PriceTargetRangeProps {
    /// Low, mean and high price target.
    #[prop(default)]
    pub targets: Prop<Vec<f64>>,
    /// Today's price.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The rail's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// the analysts' low, mean and high targets on one rail with today's price riding it, the implied upside on a readout.
#[component]
pub fn PriceTargetRange(props: PriceTargetRangeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = move |i: usize| props.targets.with(|t| t.get(i).copied().unwrap_or_default());
            let upside = move || if props.price.get() > 0.0 { 100.0 * (at(1) - props.price.get()) / props.price.get() } else { 0.0 };
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    number_display().label(copy::PR_UPSIDE()).value(Prop::bind(upside)).decimals(1u32).unit(copy::PR_PERCENT()).variant(NumberDisplayVariant::Delta).size(props.size)
                )
                .child(
                    slider().label(copy::PR_TITLE()).thumbs(ely_nsh_base::copy::parts(copy::PR_THUMBS()).into_iter().map(SharedString::from).collect::<Vec<_>>()).format(copy::PR_FORMAT()).variant(SliderVariant::Steps).disabled(true).size(props.size)
                        .value(Prop::bind(move || vec![at(0), props.price.get(), at(1), at(2)]))
                        .range(Prop::bind(move || NumberRange::new(at(0).min(props.price.get()) * 0.95, at(2).max(props.price.get()) * 1.05, 0.01)))
                )
        })
    })
}
