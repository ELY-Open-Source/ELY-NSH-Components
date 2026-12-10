//! 0558 EarlyRepaymentForm: generated from compose; renders and answers its checks.

use ely_banking::{early_repayment_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(early_repayment_form().balance(10000.0).rate(6.0).months(24).penalty(1.0)))
}

#[test]
fn early_repayment_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EXTRA PRINCIPAL").unwrap(), "missing {}; on screen: {:?}", "text:EXTRA PRINCIPAL", app.screen().texts());
    assert!(app.screen().matches("text:10000.00").unwrap(), "missing {}; on screen: {:?}", "text:10000.00", app.screen().texts());
}
