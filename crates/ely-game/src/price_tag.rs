//! 2165 PriceTag: a price: the amount with its currency, the old price and the cut when it is discounted, and free shown in place of zero. (compose d6285785)

use ely_nsh_base::{CaptionVariant, NumberDisplayVariant, Size, StackVariant, TagVariant, caption, number_display, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PriceTag`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PriceTagProps {
    /// The price.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The price before a discount; 0 for none.
    #[prop(default)]
    pub was: Prop<f64>,
    /// The currency.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Ink or outline cut.
    #[prop(default)]
    pub variant: Prop<PriceTagVariant>,
    /// The price's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PriceTag`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PriceTagVariant {
    /// An ink cut.
    #[default]
    Ink,
    /// An outline cut.
    Outline,
}

/// a price: the amount with its currency, the old price and the cut when it is discounted, and free shown in place of zero.
#[component]
pub fn PriceTag(props: PriceTagProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cut = move || { let w = props.was.get(); if w > props.price.get() && w > 0.0 { ((1.0 - props.price.get() / w) * 100.0).round() } else { 0.0 } };
            stack().variant(StackVariant::Row)
                .child(
                    number_display().value(props.price).decimals(2u32).unit(props.currency).size(props.size).variant(NumberDisplayVariant::Plain)
                        .label(Prop::bind(move || SharedString::from(if props.price.get() <= 0.0 { copy::PT_FREE() } else { copy::PT_PRICE() })))
                )
                .child(
                    dynamic(move || (cut() > 0.0).then(|| stack().variant(StackVariant::Row)
                        .child(caption().text(SharedString::from(copy::PT_WAS().replace("{n}", &format!("{:.2}", props.was.get())))).variant(CaptionVariant::Note))
                        .child(tag().size(Size::Small).label(SharedString::from(copy::PT_CUT().replace("{n}", &format!("{:.0}", cut()))))
                        .variant(match props.variant.get() { PriceTagVariant::Ink => TagVariant::Ink, PriceTagVariant::Outline => TagVariant::Outline }))))
                )
        })
    })
}
