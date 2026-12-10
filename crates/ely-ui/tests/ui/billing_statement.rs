//! 0826 BillingStatement: generated from compose; renders and answers its checks.

use ely_medical::{billing_statement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(billing_statement().due(85.0).currency("NOK").on_pay(move || said.set("pay".into()))))
}

#[test]
fn billing_statement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total due 85.00 NOK").unwrap(), "missing {}; on screen: {:?}", "label:Total due 85.00 NOK", app.screen().texts());
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}
