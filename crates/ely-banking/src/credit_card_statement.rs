//! 0524 CreditCardStatement: a credit card statement: balance, minimum due, due date and limit in a strip, the period's charges in a table, paid with one key. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, DataTableVariant, KpiStripVariant, PanelVariant, Size, button, data_table, kpi_strip, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CreditCardStatement`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CreditCardStatementProps {
    /// Statement balance, minimum due, due date and credit limit, as the caller writes them.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Date, merchant and amount per charge.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<CreditCardStatementVariant>,
    /// The rows' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CreditCardStatement`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CreditCardStatementVariant {
    /// Striped rows.
    #[default]
    Striped,
    /// Ruled ledger rows.
    Ledger,
}

/// What a [`CreditCardStatement`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CreditCardStatementEvent {
    /// Paying was asked for.
    Pay,
}

/// a credit card statement: balance, minimum due, due date and limit in a strip, the period's charges in a table, paid with one key.
#[component]
pub fn CreditCardStatement(props: CreditCardStatementProps, cx: Scope<CreditCardStatementEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::CS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    kpi_strip().label(copy::CS_FIGURES()).items(split(copy::CS_FIGURE_NAMES())).values(props.figures).variant(KpiStripVariant::Ink)
                )
                .child(
                    data_table().label(copy::CS_CHARGES()).columns(split(copy::CS_COLUMNS())).rows(props.rows).empty(copy::CS_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { CreditCardStatementVariant::Striped => DataTableVariant::Striped, CreditCardStatementVariant::Ledger => DataTableVariant::Ledger }))
                )
                .child(
                    button().label(copy::CS_PAY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CreditCardStatementEvent::Pay))
                )
        })
    })
}
