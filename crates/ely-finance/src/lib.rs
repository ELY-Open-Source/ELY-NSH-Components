//! ELY finance and trading components (金融交易), composed of `ely-base` only.

mod copy;
mod open_orders_table;
mod position_close_dialog;
mod trading_hotkey_bar;

pub use open_orders_table::{
    OpenOrdersTable, OpenOrdersTableElement, OpenOrdersTableEvent, OpenOrdersTableProps, OpenOrdersTableVariant, Order,
    OrderSide, OrderStatus, open_orders_table,
};
pub use position_close_dialog::{
    PositionCloseDialog, PositionCloseDialogElement, PositionCloseDialogEvent, PositionCloseDialogProps,
    position_close_dialog,
};
pub use trading_hotkey_bar::{
    HotkeyAction, TradingHotkeyBar, TradingHotkeyBarElement, TradingHotkeyBarEvent, TradingHotkeyBarProps,
    trading_hotkey_bar,
};
