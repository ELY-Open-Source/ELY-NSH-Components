//! 0389 TradeBlotter: the day's executions in a ledger with removable filters, the count, volume and notional totalled above. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, data_table, filter_bar, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TradeBlotter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TradeBlotterProps {
    /// Time, symbol, side, quantity, price and venue per execution.
    #[prop(default)]
    pub trades: Prop<Vec<Vec<SharedString>>>,
    /// Active filters, as the caller writes them.
    #[prop(default)]
    pub filters: Prop<Vec<SharedString>>,
    /// Trades, volume and notional, as the caller writes them.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<TradeBlotterVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TradeBlotter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TradeBlotterVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`TradeBlotter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TradeBlotterEvent {
    /// A filter was removed.
    #[args(index)]
    Remove(u32),
    /// All filters were cleared.
    Clear,
    /// A trade was opened.
    #[args(index)]
    Select(u32),
}

/// the day's executions in a ledger with removable filters, the count, volume and notional totalled above.
#[component]
pub fn TradeBlotter(props: TradeBlotterProps, cx: Scope<TradeBlotterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    kpi_strip().label(copy::TB_TOTALS()).items(split(copy::TB_TOTAL_NAMES())).values(props.totals)
                )
                .child(
                    filter_bar().label(copy::TB_FILTERS()).filters(props.filters).add(copy::TB_ADD()).clear(copy::TB_CLEAR()).remove(copy::TB_REMOVE()).count(copy::TB_COUNT())
                        .results(Prop::bind(move || props.trades.with(Vec::len) as u32))
                        .on_remove(move |i: &u32| cx.emit(TradeBlotterEvent::Remove(*i)))
                        .on_clear(move || cx.emit(TradeBlotterEvent::Clear))
                )
                .child(
                    data_table().label(copy::TB_TITLE()).columns(split(copy::TB_COLUMNS())).rows(props.trades).empty(copy::TB_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { TradeBlotterVariant::Ledger => DataTableVariant::Ledger, TradeBlotterVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(TradeBlotterEvent::Select(*i)))
                )
        })
    })
}
