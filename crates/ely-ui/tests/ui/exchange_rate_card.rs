//! 0491 ExchangeRateCard: generated from compose; renders and answers its checks.

use ely_banking::{exchange_rate_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exchange_rate_card().base("USD").quote("EUR").rate(0.5)))
}

#[test]
fn exchange_rate_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Converted amount 50.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Converted amount 50.00 EUR", app.screen().texts());
}
