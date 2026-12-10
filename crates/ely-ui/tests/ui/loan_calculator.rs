//! 0551 LoanCalculator: generated from compose; renders and answers its checks.

use ely_banking::{loan_calculator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loan_calculator().amount(1200.0).term(12.0).rate(0.0).currency("USD")))
}

#[test]
fn loan_calculator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated monthly 100.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Estimated monthly 100.00 USD", app.screen().texts());
}
