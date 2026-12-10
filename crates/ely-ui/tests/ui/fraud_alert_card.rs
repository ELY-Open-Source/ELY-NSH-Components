//! 0581 FraudAlertCard: generated from compose; renders and answers its checks.

use ely_banking::{fraud_alert_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fraud_alert_card().title("$940.00 AT VELD").time("02:14").on_not_mine(move || said.set("fraud".into()))))
}

#[test]
fn fraud_alert_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:02:14").unwrap(), "missing {}; on screen: {:?}", "text:02:14", app.screen().texts());
    app.press("text:NOT ME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fraud").unwrap(), "missing {}; on screen: {:?}", "text:said:fraud", app.screen().texts());
}
