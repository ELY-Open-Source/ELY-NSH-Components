//! 2045 PayoutDashboard: what a creator is owed: the balance, how near it is to the payout floor, the past payouts in a ledger, and a withdraw key once the floor is met. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, DataTableVariant, NumberDisplayVariant, ProgressBarVariant, Size, StackVariant, button, data_table, number_display, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PayoutDashboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PayoutDashboardProps {
    /// What is owed.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// The least that can be paid out.
    #[prop(default)]
    pub floor: Prop<f64>,
    /// The currency.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Past payouts: date, amount, method, state.
    #[prop(default)]
    pub payouts: Prop<Vec<Vec<SharedString>>>,
    /// A ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<PayoutDashboardVariant>,
}

/// The looks of [`PayoutDashboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PayoutDashboardVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Striped.
    Striped,
}

/// What a [`PayoutDashboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PayoutDashboardEvent {
    /// The withdraw key was pressed.
    Withdraw,
    /// A payout was opened.
    #[args(payout)]
    Open(u32),
}

/// what a creator is owed: the balance, how near it is to the payout floor, the past payouts in a ledger, and a withdraw key once the floor is met.
#[component]
pub fn PayoutDashboard(props: PayoutDashboardProps, cx: Scope<PayoutDashboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::PO_BALANCE()).value(props.balance).decimals(2u32).unit(props.currency).variant(NumberDisplayVariant::Plain).size(Size::Large)
                )
                .child(
                    progress_bar().label(Prop::bind(move || SharedString::from(copy::PO_FLOOR().replace("{amount}", &format!("{:.2} {}", props.floor.get(), props.currency.get()))))).format(copy::PO_FORMAT()).variant(ProgressBarVariant::Cells)
                        .value(Prop::bind(move || if props.floor.get() > 0.0 { (props.balance.get() / props.floor.get() * 100.0).min(100.0) } else { 100.0 }))
                )
                .child(
                    button().label(copy::PO_WITHDRAW()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.balance.get() < props.floor.get()))
                        .on_press(move || cx.emit(PayoutDashboardEvent::Withdraw))
                )
                .child(
                    data_table().label(copy::PO_HISTORY()).columns(split(copy::PO_COLUMNS())).rows(props.payouts).empty(copy::PO_EMPTY()).sort(copy::PO_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PayoutDashboardVariant::Ledger => DataTableVariant::Ledger, PayoutDashboardVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(PayoutDashboardEvent::Open(*i)))
                )
        })
    })
}
