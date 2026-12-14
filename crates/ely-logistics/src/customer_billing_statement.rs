//! 0813 CustomerBillingStatement: a customer's statement for the month: account, period and due date, every charge line, the total due big, and a key to download it. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, DataTableVariant, DescriptionListVariant, PanelVariant, Size, button, data_table, description_list, number_display, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CustomerBillingStatement`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CustomerBillingStatementProps {
    /// The customer.
    #[prop(default)]
    pub customer: Prop<SharedString>,
    /// Account, period and due date.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Each line: date, service, quantity, amount.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The total due.
    #[prop(default)]
    pub total: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Ledger or striped lines.
    #[prop(default)]
    pub variant: Prop<CustomerBillingStatementVariant>,
}

/// The looks of [`CustomerBillingStatement`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CustomerBillingStatementVariant {
    /// Ledger lines.
    #[default]
    Ledger,
    /// Striped lines.
    Striped,
}

/// What a [`CustomerBillingStatement`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CustomerBillingStatementEvent {
    /// A copy was asked for.
    Download,
}

/// a customer's statement for the month: account, period and due date, every charge line, the total due big, and a key to download it.
#[component]
pub fn CustomerBillingStatement(props: CustomerBillingStatementProps, cx: Scope<CustomerBillingStatementEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.customer).meta(copy::BS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    description_list().title(copy::BS_ACCOUNT()).terms(split(copy::BS_TERMS())).details(props.details).variant(DescriptionListVariant::Cells)
                )
                .child(
                    data_table().label(copy::BS_LINES()).columns(split(copy::BS_COLUMNS())).rows(props.rows).empty(copy::BS_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CustomerBillingStatementVariant::Ledger => DataTableVariant::Ledger, CustomerBillingStatementVariant::Striped => DataTableVariant::Striped }))
                )
                .child(
                    number_display().label(copy::BS_DUE()).value(props.total).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    button().label(copy::BS_DOWNLOAD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(CustomerBillingStatementEvent::Download))
                )
        })
    })
}
