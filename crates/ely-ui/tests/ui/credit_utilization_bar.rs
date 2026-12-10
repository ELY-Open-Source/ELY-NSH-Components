//! 0527 CreditUtilizationBar: generated from compose; renders and answers its checks.

use ely_banking::{credit_utilization_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_utilization_bar().used(450.0).limit(1000.0).advised(30.0).currency("USD")))
}

#[test]
fn credit_utilization_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:High use Above 30%").unwrap(), "missing {}; on screen: {:?}", "label:High use Above 30%", app.screen().texts());
    assert!(app.screen().matches("text:550.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:550.00 USD", app.screen().texts());
}
