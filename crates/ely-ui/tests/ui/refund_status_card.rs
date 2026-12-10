//! 0542 RefundStatusCard: generated from compose; renders and answers its checks.

use ely_banking::{refund_status_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_status_card().amount(42.0).currency("USD").value(1).expected("APR 18")))
}

#[test]
fn refund_status_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Refund amount 42.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Refund amount 42.00 USD", app.screen().texts());
    assert!(app.screen().matches("text:APR 18").unwrap(), "missing {}; on screen: {:?}", "text:APR 18", app.screen().texts());
}
