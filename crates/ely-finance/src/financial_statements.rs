//! 0419 FinancialStatements: income, balance sheet and cash flow by period: statement on folder tabs, annual or quarterly on a switch, line items in a ledger. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, TabsVariant, data_table, segmented_control, stack, tabs};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FinancialStatements`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FinancialStatementsProps {
    /// Period labels, newest first.
    #[prop(default)]
    pub periods: Prop<Vec<SharedString>>,
    /// Per statement, its rows: line item, then one value per period.
    #[prop(default)]
    pub statements: Prop<Vec<Vec<Vec<SharedString>>>>,
    /// The statement shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<FinancialStatementsVariant>,
}

/// The looks of [`FinancialStatements`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FinancialStatementsVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`FinancialStatements`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FinancialStatementsEvent {
    /// Another statement was shown.
    #[args(index)]
    Statement(u32),
    /// Annual or quarterly was chosen.
    #[args(index)]
    Basis(u32),
}

/// income, balance sheet and cash flow by period: statement on folder tabs, annual or quarterly on a switch, line items in a ledger.
#[component]
pub fn FinancialStatements(props: FinancialStatementsProps, cx: Scope<FinancialStatementsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let statement = signal(0u32);
            effect(move || statement.set(props.value.get()));
            let basis = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    tabs().label(copy::FS_TITLE()).tabs(split(copy::FS_STATEMENTS())).panels(split(copy::FS_PANELS())).current(Prop::bind(move || statement.get())).variant(TabsVariant::Folder)
                        .on_change(move |i: &u32| { statement.set(*i); cx.emit(FinancialStatementsEvent::Statement(*i)); })
                )
                .child(
                    segmented_control().label(copy::FS_BASIS()).items(split(copy::FS_BASES())).value(Prop::bind(move || basis.get())).size(Size::Small)
                        .on_change(move |i: &u32| { basis.set(*i); cx.emit(FinancialStatementsEvent::Basis(*i)); })
                )
                .child(
                    data_table().label(copy::FS_TITLE()).empty(copy::FS_EMPTY())
                        .columns(Prop::bind(move || std::iter::once(SharedString::from(copy::FS_ITEM())).chain(props.periods.get()).collect::<Vec<_>>()))
                        .rows(Prop::bind(move || props.statements.with(|s| s.get(statement.get() as usize).cloned().unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { FinancialStatementsVariant::Ledger => DataTableVariant::Ledger, FinancialStatementsVariant::Striped => DataTableVariant::Striped }))
                )
        })
    })
}
