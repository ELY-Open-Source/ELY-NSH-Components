//! 0377 CryptoTicker: generated from compose; renders and answers its checks.

use ely_finance::{crypto_ticker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(crypto_ticker().pair("BTC/USD").price("67,210.50").change("+2.4%").trend(vec![1.0, 2.0, 1.5]).live(true)))
}

#[test]
fn crypto_ticker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BTC/USD").unwrap(), "missing {}; on screen: {:?}", "text:BTC/USD", app.screen().texts());
    assert!(app.screen().matches("text:67,210.50").unwrap(), "missing {}; on screen: {:?}", "text:67,210.50", app.screen().texts());
}
