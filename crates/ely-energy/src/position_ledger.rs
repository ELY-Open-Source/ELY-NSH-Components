//! 2360 PositionLedger: the position ledger: the net position, and each product with its volume, energy and value, to open. (compose df1b3680)

use ely_nsh_base::{DataTableVariant, DescriptionListVariant, StackVariant, data_table, description_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PositionLedger`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PositionLedgerProps {
    /// Net volume, net energy and mark-to-market.
    #[prop(default)]
    pub net: Prop<Vec<SharedString>>,
    /// Each product: name, volume, energy and value.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A ledger or striped.
    #[prop(default)]
    pub variant: Prop<PositionLedgerVariant>,
}

/// The looks of [`PositionLedger`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PositionLedgerVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Striped.
    Striped,
}

/// What a [`PositionLedger`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PositionLedgerEvent {
    /// A product was opened.
    #[args(product)]
    Open(u32),
}

/// the position ledger: the net position, and each product with its volume, energy and value, to open.
#[component]
pub fn PositionLedger(props: PositionLedgerProps, cx: Scope<PositionLedgerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::PL_NET()).terms(split(copy::PL_TERMS())).details(props.net).variant(DescriptionListVariant::Cells)
                )
                .child(
                    data_table().label(copy::PL_TITLE()).columns(split(copy::PL_COLUMNS())).rows(props.rows).empty(copy::PL_EMPTY()).sort(copy::PL_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { PositionLedgerVariant::Ledger => DataTableVariant::Ledger, PositionLedgerVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(PositionLedgerEvent::Open(*i)))
                )
        })
    })
}
