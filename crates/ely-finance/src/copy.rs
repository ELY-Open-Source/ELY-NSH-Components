//! The writer's copy, verbatim.

pub(crate) const OPEN_ORDERS: &str = "OPEN ORDERS";
pub(crate) const ORDER_HISTORY: &str = "ORDER HISTORY";
pub(crate) const ORDER: &str = "ORDER";
pub(crate) const SYMBOL: &str = "SYMBOL";
pub(crate) const SIDE: &str = "SIDE";
pub(crate) const QTY: &str = "QTY";
pub(crate) const PRICE: &str = "PRICE";
pub(crate) const STATUS: &str = "STATUS";
pub(crate) const TIME: &str = "TIME";
pub(crate) const BUY: &str = "BUY";
pub(crate) const SELL: &str = "SELL";
pub(crate) const OPEN: &str = "OPEN";
pub(crate) const PARTIAL: &str = "PARTIAL";
pub(crate) const FILLED: &str = "FILLED";
pub(crate) const CANCELLED: &str = "CANCELLED";
pub(crate) const CLOSE_TITLE: &str = "CLOSE POSITION";
pub(crate) const CLOSE_SIZE: &str = "CLOSE SIZE";
pub(crate) const CLOSE_CONFIRM: &str = "CONFIRM CLOSE";
pub(crate) const CLOSE_CANCEL: &str = "CANCEL";

/// `Close {qty} {symbol} at market price.`
pub(crate) fn close_body(qty: &str, symbol: &str) -> String {
    format!("Close {qty} {symbol} at market price.")
}

/// `{percent}%`
pub(crate) fn close_percent(percent: f32) -> String {
    format!("{percent}%")
}
