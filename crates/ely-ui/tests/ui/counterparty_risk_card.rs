//! 0452 CounterpartyRiskCard: generated from compose; renders and answers its checks.

use ely_finance::{counterparty_risk_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(counterparty_risk_card().name("BANK A").score(72.0).terms(vec!["A+".into()])))
}

#[test]
fn counterparty_risk_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BANK A").unwrap(), "missing {}; on screen: {:?}", "text:BANK A", app.screen().texts());
    assert!(app.screen().matches("text:A+").unwrap(), "missing {}; on screen: {:?}", "text:A+", app.screen().texts());
}
