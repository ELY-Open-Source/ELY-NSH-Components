//! 1113 CreditBalance: prepaid credit: the balance, its burn day by day as a trace, how many days it lasts at that rate, and an amount to top up with a buy key. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, NumberDisplayVariant, NumberFieldVariant, NumberRange, Size, SparklineVariant, StackVariant, TextVariant, button, number_display, number_field, sparkline, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CreditBalance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CreditBalanceProps {
    /// The credit left.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Credit used per day, oldest first.
    #[prop(default)]
    pub burn: Prop<Vec<f64>>,
    /// A plain or signed readout.
    #[prop(default)]
    pub variant: Prop<CreditBalanceVariant>,
}

/// The looks of [`CreditBalance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CreditBalanceVariant {
    /// Plain.
    #[default]
    Plain,
    /// Signed against yesterday.
    Delta,
}

/// What a [`CreditBalance`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CreditBalanceEvent {
    /// Topping up was asked for.
    #[args(amount)]
    Buy(f64),
}

/// prepaid credit: the balance, its burn day by day as a trace, how many days it lasts at that rate, and an amount to top up with a buy key.
#[component]
pub fn CreditBalance(props: CreditBalanceProps, cx: Scope<CreditBalanceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let amount = signal(100.0f64);
            let daily = move || props.burn.with(|b| if b.is_empty() { 0.0 } else { b.iter().sum::<f64>() / b.len() as f64 });
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::CB_BALANCE()).value(props.balance).decimals(2).unit(props.currency)
                        .variant(Prop::bind(move || match props.variant.get() { CreditBalanceVariant::Plain => NumberDisplayVariant::Plain, CreditBalanceVariant::Delta => NumberDisplayVariant::Delta }))
                )
                .child(
                    sparkline().label(copy::CB_BURN()).values(props.burn).unit(props.currency).variant(SparklineVariant::Bars).size(Size::Small)
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(if daily() > 0.0 { copy::CB_LASTS().replace("{n}", &format!("{:.0}", props.balance.get() / daily())) } else { copy::CB_IDLE().to_string() })))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::CB_AMOUNT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(10.0, 10000.0, 10.0)).units(Prop::bind(move || vec![props.currency.get()])).variant(NumberFieldVariant::Currency).size(Size::Small)
                                .on_change(move |v: &f64| amount.set(*v))
                        )
                        .child(
                            button().label(copy::CB_BUY()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(CreditBalanceEvent::Buy(amount.get())))
                        )
                )
        })
    })
}
