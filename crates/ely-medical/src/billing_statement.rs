//! 0826 BillingStatement: a medical bill: each service with what was charged, what insurance paid and what the patient owes, the balance due large, and a key to pay it. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, DataTableVariant, PanelVariant, Size, StackVariant, button, data_table, number_display, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BillingStatement`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BillingStatementProps {
    /// Each line: date, service, charged, insurance paid, you owe.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The balance due.
    #[prop(default)]
    pub due: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<BillingStatementVariant>,
}

/// The looks of [`BillingStatement`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BillingStatementVariant {
    /// Ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`BillingStatement`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BillingStatementEvent {
    /// Paying was asked for.
    Pay,
}

/// a medical bill: each service with what was charged, what insurance paid and what the patient owes, the balance due large, and a key to pay it.
#[component]
pub fn BillingStatement(props: BillingStatementProps, cx: Scope<BillingStatementEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::BS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    data_table().label(copy::BS_LABEL()).columns(split(copy::BS_COLUMNS())).rows(props.rows).empty(copy::BS_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { BillingStatementVariant::Ledger => DataTableVariant::Ledger, BillingStatementVariant::Striped => DataTableVariant::Striped }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::BS_DUE()).value(props.due).decimals(2).unit(props.currency).size(Size::Large)
                        )
                        .child(
                            button().label(copy::BS_PAY()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.due.get() <= 0.0)).on_press(move || cx.emit(BillingStatementEvent::Pay))
                        )
                )
        })
    })
}
