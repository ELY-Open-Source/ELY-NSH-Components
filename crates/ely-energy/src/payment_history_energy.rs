//! 2389 PaymentHistoryEnergy: bill payments: the balance due, a key to pay it, and each payment with date, amount, method and status, to open. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, DataTableVariant, NumberDisplayVariant, StackVariant, button, data_table, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PaymentHistoryEnergy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PaymentHistoryEnergyProps {
    /// The balance due.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// Each payment: date, amount, method and status.
    #[prop(default)]
    pub payments: Prop<Vec<Vec<SharedString>>>,
    /// Striped or an outline.
    #[prop(default)]
    pub variant: Prop<PaymentHistoryEnergyVariant>,
}

/// The looks of [`PaymentHistoryEnergy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaymentHistoryEnergyVariant {
    /// Striped.
    #[default]
    Striped,
    /// An outline.
    Outline,
}

/// What a [`PaymentHistoryEnergy`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaymentHistoryEnergyEvent {
    /// Pay was pressed.
    Pay,
    /// A payment was opened.
    #[args(payment)]
    Open(u32),
}

/// bill payments: the balance due, a key to pay it, and each payment with date, amount, method and status, to open.
#[component]
pub fn PaymentHistoryEnergy(props: PaymentHistoryEnergyProps, cx: Scope<PaymentHistoryEnergyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().value(props.balance).decimals(2).label(copy::PH_BALANCE()).unit(copy::PH_CURRENCY()).variant(NumberDisplayVariant::Plain)
                        )
                        .child(
                            button().label(copy::PH_PAY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PaymentHistoryEnergyEvent::Pay))
                        )
                )
                .child(
                    data_table().label(copy::PH_TITLE()).columns(split(copy::PH_COLUMNS())).rows(props.payments).empty(copy::PH_EMPTY()).sort(copy::PH_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { PaymentHistoryEnergyVariant::Striped => DataTableVariant::Striped, PaymentHistoryEnergyVariant::Outline => DataTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(PaymentHistoryEnergyEvent::Open(*i)))
                )
        })
    })
}
