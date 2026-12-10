//! 0481 MonthlyCashflow: generated from compose; renders and answers its checks.

use ely_banking::{monthly_cashflow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(monthly_cashflow().months(vec!["JAN".into()]).inflow(vec![500.0]).outflow(vec![200.0]).currency("USD")))
}

#[test]
fn monthly_cashflow_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:300.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:300.00 USD", app.screen().texts());
}
