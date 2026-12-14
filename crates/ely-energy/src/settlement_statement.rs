//! 2361 SettlementStatement: a settlement statement: the period, market and invoice, each charge line, the amount due, and a key to download it. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, DataTableVariant, DescriptionListVariant, NumberDisplayVariant, PanelVariant, Size, button, data_table, description_list, number_display, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SettlementStatement`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SettlementStatementProps {
    /// Period, market and invoice number.
    #[prop(default)]
    pub header: Prop<Vec<SharedString>>,
    /// Each charge: item, quantity, rate and amount.
    #[prop(default)]
    pub lines: Prop<Vec<Vec<SharedString>>>,
    /// The amount due.
    #[prop(default)]
    pub due: Prop<f64>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<SettlementStatementVariant>,
}

/// The looks of [`SettlementStatement`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SettlementStatementVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`SettlementStatement`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SettlementStatementEvent {
    /// Download was pressed.
    Download,
}

/// a settlement statement: the period, market and invoice, each charge line, the amount due, and a key to download it.
#[component]
pub fn SettlementStatement(props: SettlementStatementProps, cx: Scope<SettlementStatementEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::SS_TITLE()).meta(copy::SS_META())
                .variant(Prop::bind(move || match props.variant.get() { SettlementStatementVariant::Sheet => PanelVariant::Ruled, SettlementStatementVariant::Bare => PanelVariant::Inset }))
                .child(
                    description_list().terms(split(copy::SS_TERMS())).details(props.header).variant(DescriptionListVariant::Rows)
                )
                .child(
                    data_table().label(copy::SS_LINES()).columns(split(copy::SS_COLUMNS())).rows(props.lines).empty(copy::SS_EMPTY()).sort(copy::SS_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                )
                .child(
                    number_display().value(props.due).decimals(2).label(copy::SS_DUE()).unit(copy::SS_CURRENCY()).variant(NumberDisplayVariant::Plain)
                )
                .child(
                    button().label(copy::SS_DOWNLOAD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(SettlementStatementEvent::Download))
                )
        })
    })
}
