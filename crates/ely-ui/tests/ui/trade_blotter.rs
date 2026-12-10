//! 0389 TradeBlotter: generated from compose; renders and answers its checks.

use ely_finance::{trade_blotter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trade_blotter().trades(vec![vec!["09:31".into(), "AAPL".into(), "BUY".into(), "100".into(), "189.30".into(), "XNAS".into()]])
    .filters(vec!["AAPL".into()]).on_clear(move || said.set("clear".into()))))
}

#[test]
fn trade_blotter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:XNAS").unwrap(), "missing {}; on screen: {:?}", "text:XNAS", app.screen().texts());
    app.press("text:CLEAR ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}
