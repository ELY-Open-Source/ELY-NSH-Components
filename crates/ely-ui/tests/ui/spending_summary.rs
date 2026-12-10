//! 0479 SpendingSummary: generated from compose; renders and answers its checks.

use ely_banking::{spending_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(spending_summary().spent(vec![100.0, 1500.0, 9000.0]).budgets(vec![200.0, 2000.0, 24000.0]).daily(vec![10.0, 20.0]).currency("USD")))
}

#[test]
fn spending_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total spent 1500.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Total spent 1500.00 USD", app.screen().texts());
    app.press("text:WEEK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Total spent 100.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Total spent 100.00 USD", app.screen().texts());
}
