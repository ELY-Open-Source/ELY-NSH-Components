//! 0428 InsiderTradesTable: insider buys and sells with role, shares and value, the net over six months on a sparkline and in a strip. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, Size, SparklineVariant, StackVariant, data_table, kpi_strip, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InsiderTradesTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InsiderTradesTableProps {
    /// Date, insider, role, type, shares and value per trade.
    #[prop(default)]
    pub trades: Prop<Vec<Vec<SharedString>>>,
    /// Net insider shares per month.
    #[prop(default)]
    pub net: Prop<Vec<f64>>,
    /// Buys, sells and net, as the caller writes them.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<InsiderTradesTableVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`InsiderTradesTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InsiderTradesTableVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`InsiderTradesTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InsiderTradesTableEvent {
    /// A trade was opened.
    #[args(index)]
    Select(u32),
}

/// insider buys and sells with role, shares and value, the net over six months on a sparkline and in a strip.
#[component]
pub fn InsiderTradesTable(props: InsiderTradesTableProps, cx: Scope<InsiderTradesTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            kpi_strip().label(copy::IT_TOTALS()).items(split(copy::IT_TOTAL_NAMES())).values(props.totals)
                        )
                        .child(
                            sparkline().label(copy::IT_NET()).values(props.net).variant(SparklineVariant::Bars).size(props.size)
                        )
                )
                .child(
                    data_table().label(copy::IT_TITLE()).columns(split(copy::IT_COLUMNS())).rows(props.trades).empty(copy::IT_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { InsiderTradesTableVariant::Ledger => DataTableVariant::Ledger, InsiderTradesTableVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(InsiderTradesTableEvent::Select(*i)))
                )
        })
    })
}
