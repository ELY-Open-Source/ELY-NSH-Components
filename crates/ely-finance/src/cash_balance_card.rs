//! 0407 CashBalanceCard: cash by currency: the settled balance large, unsettled and withdrawable below, deposit and withdraw one press away. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, CardVariant, DescriptionListVariant, Size, StackVariant, button, card, description_list, number_display, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CashBalanceCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CashBalanceCardProps {
    /// Currency codes.
    #[prop(default)]
    pub currencies: Prop<Vec<SharedString>>,
    /// Per currency: settled, unsettled and withdrawable.
    #[prop(default)]
    pub balances: Prop<Vec<Vec<f64>>>,
    /// The currency shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Outline or rail card.
    #[prop(default)]
    pub variant: Prop<CashBalanceCardVariant>,
}

/// The looks of [`CashBalanceCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CashBalanceCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A card with a side rail.
    Rail,
}

/// What a [`CashBalanceCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CashBalanceCardEvent {
    /// Another currency was shown.
    #[args(index)]
    Currency(u32),
    /// Deposit was asked for.
    Deposit,
    /// Withdraw was asked for.
    Withdraw,
}

/// cash by currency: the settled balance large, unsettled and withdrawable below, deposit and withdraw one press away.
#[component]
pub fn CashBalanceCard(props: CashBalanceCardProps, cx: Scope<CashBalanceCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let currency = signal(0u32);
            effect(move || currency.set(props.value.get()));
            let at = move |k: usize| props.balances.with(|b| b.get(currency.get() as usize).and_then(|r| r.get(k).copied()).unwrap_or_default());
            let terms = ely_nsh_base::copy::parts(copy::CA_TERMS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            card().title(copy::CA_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { CashBalanceCardVariant::Outline => CardVariant::Outline, CashBalanceCardVariant::Rail => CardVariant::Rail }))
                .child(
                    segmented_control().label(copy::CA_CURRENCY()).items(props.currencies).value(Prop::bind(move || currency.get())).size(Size::Small)
                        .on_change(move |i: &u32| { currency.set(*i); cx.emit(CashBalanceCardEvent::Currency(*i)); })
                )
                .child(
                    number_display().label(copy::CA_SETTLED()).value(Prop::bind(move || at(0))).decimals(2u32).unit(Prop::bind(move || props.currencies.with(|c| c.get(currency.get() as usize).cloned().unwrap_or_default()))).size(Size::Large)
                )
                .child(
                    description_list().title(copy::CA_DETAIL()).terms(terms).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![format!("{:.2}", at(1)).into(), format!("{:.2}", at(2)).into()]))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CA_WITHDRAW()).variant(ButtonVariant::Outline).on_press(move || cx.emit(CashBalanceCardEvent::Withdraw))
                        )
                        .child(
                            button().label(copy::CA_DEPOSIT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CashBalanceCardEvent::Deposit))
                        )
                )
        })
    })
}
