//! 0395 TradingHotkeyBar: actions fired by press, reported by id.

use ely_nsh_base::ButtonVariant;
use ely_nsh_finance::{HotkeyAction, trading_hotkey_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let last = signal(SharedString::from("none"));
    let actions = vec![
        HotkeyAction { id: "buy".into(), label: "BUY".into(), key: "f1".into(), variant: ButtonVariant::Accent },
        HotkeyAction { id: "sell".into(), label: "SELL".into(), key: "f2".into(), variant: ButtonVariant::Primary },
    ];
    view()
        .child(trading_hotkey_bar().actions(actions).on_action(move |id: &SharedString| last.set(id.clone())))
        .child(text(move || format!("last:{}", last.get())))
}

#[test]
fn labels_show_their_keys() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("BUY [F1]") && app.shows("SELL [F2]"));
}

#[test]
fn a_press_reports_the_action() {
    let (mut app, _) = start::<Probe>();
    app.press("SELL [F2]").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("last:sell"));
}
