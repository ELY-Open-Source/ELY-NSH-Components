//! 0484 NetWorthCard: generated from compose; renders and answers its checks.

use ely_banking::{net_worth_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(net_worth_card().assets(1000.0).liabilities(250.0).currency("USD")))
}

#[test]
fn net_worth_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:750.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:750.00 USD", app.screen().texts());
    assert!(app.screen().matches("text:250.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:250.00 USD", app.screen().texts());
}
