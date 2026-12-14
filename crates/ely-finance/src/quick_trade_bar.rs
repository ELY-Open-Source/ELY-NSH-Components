//! 0381 QuickTradeBar: one-hold trading: the bid and ask on two hold keys either side of the quantity; holding fires at that price. (compose b5d59089)

use ely_nsh_base::{HoldButtonVariant, NumberFieldVariant, NumberRange, Size, StackVariant, hold_button, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuickTradeBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuickTradeBarProps {
    /// The best bid.
    #[prop(default)]
    pub bid: Prop<f64>,
    /// The best ask.
    #[prop(default)]
    pub ask: Prop<f64>,
    /// The quantity it starts with.
    #[prop(default)]
    pub qty: Prop<f64>,
    /// The keys' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`QuickTradeBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuickTradeBarEvent {
    /// The sell key was held through.
    #[args(qty, price)]
    Sell(f64, f64),
    /// The buy key was held through.
    #[args(qty, price)]
    Buy(f64, f64),
}

/// one-hold trading: the bid and ask on two hold keys either side of the quantity; holding fires at that price.
#[component]
pub fn QuickTradeBar(props: QuickTradeBarProps, cx: Scope<QuickTradeBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let qty = signal(1.0f64);
            effect(move || qty.set(props.qty.get().max(1.0)));
            stack().variant(StackVariant::Row).size(props.size)
                .child(
                    hold_button().label(Prop::bind(move || SharedString::from(copy::QT_SELL().replace("{price}", &format!("{:.2}", props.bid.get()))))).variant(HoldButtonVariant::Erase).size(props.size)
                        .on_confirm(move || cx.emit(QuickTradeBarEvent::Sell(qty.get(), props.bid.get())))
                )
                .child(
                    number_field().label(copy::QT_QTY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(1.0, 1e6, 1.0)).variant(NumberFieldVariant::Spin).size(props.size)
                        .on_change(move |v: &f64| qty.set(*v))
                )
                .child(
                    hold_button().label(Prop::bind(move || SharedString::from(copy::QT_BUY().replace("{price}", &format!("{:.2}", props.ask.get()))))).variant(HoldButtonVariant::Confirm).size(props.size)
                        .on_confirm(move || cx.emit(QuickTradeBarEvent::Buy(qty.get(), props.ask.get())))
                )
        })
    })
}
