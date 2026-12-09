//! 0386 OpenOrdersTable: orders in a sortable, virtualized table; 0387 OrderHistoryTable is its `history` variant.

use ely_base::{DataTableVariant, Size, data_table};
use nsh_core::prelude::*;

use crate::copy;

/// Which side an [`Order`] trades.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OrderSide {
    /// Buys.
    #[default]
    Buy,
    /// Sells.
    Sell,
}

/// Where an [`Order`] stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OrderStatus {
    /// Working, nothing filled.
    #[default]
    Open,
    /// Working, part filled.
    Partial,
    /// Done, all filled.
    Filled,
    /// Done, withdrawn.
    Cancelled,
}

/// One row of an [`OpenOrdersTable`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct Order {
    /// What the table reports when the row is selected.
    pub id: SharedString,
    /// The instrument.
    pub symbol: SharedString,
    /// Buy or sell.
    pub side: OrderSide,
    /// The quantity.
    pub qty: f64,
    /// The limit price.
    pub price: f64,
    /// Where it stands.
    pub status: OrderStatus,
    /// When it was placed, as the caller writes it.
    pub time: SharedString,
}

/// The look of an [`OpenOrdersTable`]; `open` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OpenOrdersTableVariant {
    /// Working orders, outlined rows.
    #[default]
    Open,
    /// Alias 0387 OrderHistoryTable: past orders, striped rows.
    History,
}

/// The props of [`OpenOrdersTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OpenOrdersTableProps {
    /// The orders, in the order they show until a column is sorted.
    pub orders: Prop<Vec<Order>>,
    /// Working orders or history.
    #[prop(default)]
    pub variant: Prop<OpenOrdersTableVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`OpenOrdersTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OpenOrdersTableEvent {
    /// A row was selected.
    #[args(id)]
    Select(SharedString),
}

/// The cells of `order`, in column order.
fn cells(order: &Order) -> Vec<SharedString> {
    let side = match order.side {
        OrderSide::Buy => copy::BUY,
        OrderSide::Sell => copy::SELL,
    };
    let status = match order.status {
        OrderStatus::Open => copy::OPEN,
        OrderStatus::Partial => copy::PARTIAL,
        OrderStatus::Filled => copy::FILLED,
        OrderStatus::Cancelled => copy::CANCELLED,
    };
    vec![
        order.id.clone(),
        order.symbol.clone(),
        side.into(),
        order.qty.to_string().into(),
        format!("{:.2}", order.price).into(),
        status.into(),
        order.time.clone(),
    ]
}

/// Orders by id, symbol, side, quantity, price, status and time; any column sorts, a press selects.
#[component]
pub fn OpenOrdersTable(props: OpenOrdersTableProps, cx: Scope<OpenOrdersTableEvent>) -> impl IntoElement {
    let columns = [copy::ORDER, copy::SYMBOL, copy::SIDE, copy::QTY, copy::PRICE, copy::STATUS, copy::TIME];
    data_table()
        .columns(columns.into_iter().map(SharedString::from).collect::<Vec<_>>())
        .rows(Prop::bind(move || props.orders.with(|orders| orders.iter().map(cells).collect())))
        .label(Prop::bind(move || match props.variant.get() {
            OpenOrdersTableVariant::Open => copy::OPEN_ORDERS.into(),
            OpenOrdersTableVariant::History => copy::ORDER_HISTORY.into(),
        }))
        .variant(Prop::bind(move || match props.variant.get() {
            OpenOrdersTableVariant::Open => DataTableVariant::Outline,
            OpenOrdersTableVariant::History => DataTableVariant::Striped,
        }))
        .size(props.size)
        .on_select(move |index: &u32| {
            let id = props.orders.with_untracked(|orders| orders[*index as usize].id.clone());
            cx.emit(OpenOrdersTableEvent::Select(id));
        })
}
