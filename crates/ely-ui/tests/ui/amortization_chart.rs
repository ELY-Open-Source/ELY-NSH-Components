//! 0559 AmortizationChart: generated from compose; renders and answers its checks.

use ely_banking::{amortization_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(amortization_chart().principal(12000.0).rate(5.0).years(3).currency("USD")))
}

#[test]
fn amortization_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:REMAINING BALANCE").unwrap(), "missing {}; on screen: {:?}", "text:REMAINING BALANCE", app.screen().texts());
}
