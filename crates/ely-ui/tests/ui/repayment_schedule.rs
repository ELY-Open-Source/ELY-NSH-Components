//! 0557 RepaymentSchedule: generated from compose; renders and answers its checks.

use ely_banking::{repayment_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(repayment_schedule().principal(1200.0).rate(0.0).months(12)).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn repayment_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Monthly payment 100.00").unwrap(), "missing {}; on screen: {:?}", "label:Monthly payment 100.00", app.screen().texts());
    assert!(app.screen().matches("text:1200.00").unwrap(), "missing {}; on screen: {:?}", "text:1200.00", app.screen().texts());
}
