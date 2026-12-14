//! 0680 TieredDiscountBar: spend-more-save-more: a bar of the subtotal against the top tier, each tier a lamp that lights when reached, and what the next one needs. (compose bb3b4726)

use ely_nsh_base::{LedIndicatorVariant, ProgressBarVariant, StackVariant, TextVariant, led_indicator, progress_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TieredDiscountBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TieredDiscountBarProps {
    /// The cart's subtotal.
    #[prop(default)]
    pub subtotal: Prop<f64>,
    /// Each tier's spend, lowest first.
    #[prop(default)]
    pub thresholds: Prop<Vec<f64>>,
    /// Each tier's reward.
    #[prop(default)]
    pub rewards: Prop<Vec<SharedString>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A filled or celled bar.
    #[prop(default)]
    pub variant: Prop<TieredDiscountBarVariant>,
}

/// The looks of [`TieredDiscountBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TieredDiscountBarVariant {
    /// A filled bar.
    #[default]
    Fill,
    /// A celled bar.
    Cells,
}

/// spend-more-save-more: a bar of the subtotal against the top tier, each tier a lamp that lights when reached, and what the next one needs.
#[component]
pub fn TieredDiscountBar(props: TieredDiscountBarProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let top = move || props.thresholds.with(|t| t.last().copied().unwrap_or(1.0)).max(1.0);
            let next = move || props.thresholds.with(|t| t.iter().position(|x| *x > props.subtotal.get()));
            let lamps = dynamic(move || stack().variant(StackVariant::Row).children(props.thresholds.get().into_iter().enumerate().map(|(i, at)|
                led_indicator().label(props.rewards.with(|r| r.get(i).cloned().unwrap_or_default())).lit(props.subtotal.get() >= at)
                    .on(copy::TB_REACHED()).off(SharedString::from(copy::TB_AT().replace("{amount}", &format!("{at:.0}")))).variant(LedIndicatorVariant::Accent))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::TB_LABEL()).value(Prop::bind(move || (props.subtotal.get() / top()).min(1.0))).format(copy::TB_FORMAT())
                        .variant(Prop::bind(move || match props.variant.get() { TieredDiscountBarVariant::Fill => ProgressBarVariant::Fill, TieredDiscountBarVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    lamps
                )
                .child(
                    text().variant(TextVariant::Body).text(Prop::bind(move || SharedString::from(match next() {
                        Some(i) => copy::TB_NEXT().replace("{amount}", &format!("{:.2}", props.thresholds.with(|t| t[i]) - props.subtotal.get())).replace("{currency}", &props.currency.get()).replace("{reward}", &props.rewards.with(|r| r.get(i).cloned().unwrap_or_default())),
                        None => copy::TB_TOP().to_string(),
                        })))
                )
        })
    })
}
