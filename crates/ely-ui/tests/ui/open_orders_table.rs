//! 0386 OpenOrdersTable and its 0387 OrderHistoryTable variant: orders as rows, selected by id.

use ely_nsh_finance::{OpenOrdersTableVariant, Order, OrderSide, OrderStatus, open_orders_table};
use nsh_core::prelude::*;

use crate::start;

fn orders() -> Vec<Order> {
    let order = |id: &str, side, qty, status| Order {
        id: SharedString::from(id.to_owned()),
        symbol: "AAPL".into(),
        side,
        qty,
        price: 187.5,
        status,
        time: "09:30:00".into(),
    };
    vec![order("A1", OrderSide::Buy, 100.0, OrderStatus::Open), order("A2", OrderSide::Sell, 40.0, OrderStatus::Partial)]
}

#[component]
fn Open() -> impl IntoElement {
    let last = signal(SharedString::from("none"));
    view()
        .child(text(move || format!("selected:{}", last.get())))
        .child(open_orders_table().orders(orders()).on_select(move |id: &SharedString| last.set(id.clone())))
}

#[component]
fn History() -> impl IntoElement {
    open_orders_table().orders(orders()).variant(OpenOrdersTableVariant::History)
}

#[test]
fn rows_show_side_price_and_status_words() {
    let (app, _) = start::<Open>();
    for word in ["ORDER", "STATUS", "BUY", "SELL", "187.50", "OPEN", "PARTIAL", "09:30:00"] {
        assert!(app.shows(word), "{word}: {:?}", app.screen().texts());
    }
    assert_eq!(app.screen().count("role:list[OPEN ORDERS]"), Ok(1));
}

#[test]
fn a_press_reports_the_order_id() {
    let (mut app, _) = start::<Open>();
    app.press("A2").unwrap();
    assert!(app.settle());
    assert!(app.shows("selected:A2"), "{:?}", app.screen().texts());
}

#[test]
fn the_history_variant_names_itself() {
    let (app, _) = start::<History>();
    assert_eq!(app.screen().count("role:list[ORDER HISTORY]"), Ok(1));
}

#[test]
fn seven_columns_on_a_phone_keep_their_minimum_and_scroll_sideways() {
    let (_app, seen) = start::<Open>();
    let widths: Vec<f32> = seen
        .lock()
        .unwrap()
        .iter()
        .filter_map(|item| match item {
            nsh_core::MountItem::Frame { frame, .. } => Some(frame.size.width.0),
            _ => None,
        })
        .collect();
    let column = 3.0 * ely_nsh_base::tokens::size::CONTROL.0;
    assert!(widths.contains(&(7.0 * column)) && widths.contains(&column), "{widths:?}");
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([
        ("OPEN_ORDERS".into(), "QV0".into()),
        ("ORDER".into(), "QV1".into()),
        ("SYMBOL".into(), "QV2".into()),
        ("SIDE".into(), "QV3".into()),
        ("BUY".into(), "QV4".into()),
        ("SELL".into(), "QV5".into()),
        ("OPEN".into(), "QV6".into()),
        ("PARTIAL".into(), "QV7".into()),
    ])
}

#[component]
fn OpenPreCopy() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    open_orders_table().orders(orders())
}

#[component]
fn OpenLiveCopy() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| {
        ely_nsh_finance::copy::register();
        ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    });
    open_orders_table().orders(orders())
}

#[test]
fn open_orders_table_overrides_copy() {
    let pre = crate::screen_texts(&crate::start_bare::<OpenPreCopy>(nsh_core::time::Clock::system()));
    let mut live = crate::start_bare::<OpenLiveCopy>(nsh_core::time::Clock::system());
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre);
    assert_ne!(after, before);
    assert!(live.shows("QV1") && live.shows("QV4") && live.shows("STATUS"), "un-overridden key must fall back: {after:?}");
}
