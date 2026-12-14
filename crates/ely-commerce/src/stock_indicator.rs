//! 0595 StockIndicator: how much is left as a lit bar out of a full shelf, with a note that turns to low stock under a threshold and sold out at none. (compose bb3b4726)

use ely_nsh_base::{CalloutVariant, LedBarVariant, Size, StackVariant, callout, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StockIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StockIndicatorProps {
    /// How many are left.
    #[prop(default)]
    pub count: Prop<u32>,
    /// At or under this, stock is low.
    #[prop(default)]
    pub low: Prop<u32>,
    /// A full shelf.
    #[prop(default)]
    pub full: Prop<u32>,
    /// Block or dot segments.
    #[prop(default)]
    pub variant: Prop<StockIndicatorVariant>,
    /// The bar's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`StockIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StockIndicatorVariant {
    /// Block segments.
    #[default]
    Block,
    /// Dot segments.
    Dot,
}

/// how much is left as a lit bar out of a full shelf, with a note that turns to low stock under a threshold and sold out at none.
#[component]
pub fn StockIndicator(props: StockIndicatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let state = move || { let n = props.count.get(); if n == 0 { 2 } else if n <= props.low.get() { 1 } else { 0 } };
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::SI_LABEL()).segments(10).size(props.size)
                        .value(Prop::bind(move || props.count.get() as f32 / props.full.get().max(1) as f32))
                        .readout(Prop::bind(move || SharedString::from(copy::SI_COUNT().replace("{n}", &props.count.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { StockIndicatorVariant::Block => LedBarVariant::Block, StockIndicatorVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    callout()
                        .variant(Prop::bind(move || if state() == 0 { CalloutVariant::Note } else { CalloutVariant::Warning }))
                        .title(Prop::bind(move || SharedString::from(&[copy::SI_IN(), copy::SI_LOW(), copy::SI_OUT()][state()])))
                        .body(Prop::bind(move || SharedString::from(&[copy::SI_IN_BODY(), copy::SI_LOW_BODY(), copy::SI_OUT_BODY()][state()])))
                )
        })
    })
}
