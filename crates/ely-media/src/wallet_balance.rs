//! 2051 WalletBalance: a creator wallet: the balance, its trace over recent weeks, set top-up amounts, and keys to top up or send to the bank. (compose 91068e5b)

use ely_nsh_base::{ButtonGroupVariant, ButtonVariant, NumberDisplayVariant, Size, SparklineVariant, StackVariant, button, button_group, number_display, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WalletBalance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WalletBalanceProps {
    /// The balance.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// The currency.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// The balance over recent weeks.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// The set top-up amounts.
    #[prop(default)]
    pub amounts: Prop<Vec<SharedString>>,
    /// A line or bars.
    #[prop(default)]
    pub variant: Prop<WalletBalanceVariant>,
}

/// The looks of [`WalletBalance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WalletBalanceVariant {
    /// A line.
    #[default]
    Line,
    /// Bars.
    Bars,
}

/// What a [`WalletBalance`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WalletBalanceEvent {
    /// A top-up amount was chosen.
    #[args(amount)]
    TopUp(u32),
    /// Sending to the bank was asked for.
    Withdraw,
}

/// a creator wallet: the balance, its trace over recent weeks, set top-up amounts, and keys to top up or send to the bank.
#[component]
pub fn WalletBalance(props: WalletBalanceProps, cx: Scope<WalletBalanceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::WB_BALANCE()).value(props.balance).decimals(2u32).unit(props.currency).variant(NumberDisplayVariant::Delta).size(Size::Large)
                )
                .child(
                    sparkline().label(copy::WB_TREND()).values(props.trend).unit(props.currency)
                        .variant(Prop::bind(move || match props.variant.get() { WalletBalanceVariant::Line => SparklineVariant::Line, WalletBalanceVariant::Bars => SparklineVariant::Bars }))
                )
                .child(
                    button_group().label(copy::WB_TOP_UP()).items(props.amounts).variant(ButtonGroupVariant::Outline).size(Size::Small)
                        .on_press(move |i: &u32| cx.emit(WalletBalanceEvent::TopUp(*i)))
                )
                .child(
                    button().label(copy::WB_WITHDRAW()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(WalletBalanceEvent::Withdraw))
                )
        })
    })
}
