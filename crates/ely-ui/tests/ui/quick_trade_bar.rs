//! 0381 QuickTradeBar: generated from compose; renders and answers its checks.

use ely_finance::{quick_trade_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quick_trade_bar().bid(189.30).ask(189.31).qty(5.0)))
}

#[test]
fn quick_trade_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Quantity").unwrap(), "missing {}; on screen: {:?}", "label:Quantity", app.screen().texts());
}
