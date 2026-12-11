//! 2358 IntradayTrading: generated from compose; renders and answers its checks.

use ely_energy::{IntradayTradingEvent, intraday_trading};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(intraday_trading().contract("Q 14:15").on_order(move |e: &IntradayTradingEvent| { let IntradayTradingEvent::Order(s, v, _) = e; said.set(format!("order {s} {v}").into()) }))))
}

#[test]
fn intraday_trading_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Sell").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PLACE ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order 1 5").unwrap(), "missing {}; on screen: {:?}", "text:said:order 1 5", app.screen().texts());
}
