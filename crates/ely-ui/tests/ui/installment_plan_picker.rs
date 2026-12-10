//! 0526 InstallmentPlanPicker: generated from compose; renders and answers its checks.

use ely_banking::{installment_plan_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(installment_plan_picker().amount(1200.0).months(vec![3, 12]).fees(vec![0.0, 0.5]).currency("USD")))
}

#[test]
fn installment_plan_picker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:400.00").unwrap(), "missing {}; on screen: {:?}", "text:400.00", app.screen().texts());
    assert!(app.screen().matches("text:1272.00").unwrap(), "missing {}; on screen: {:?}", "text:1272.00", app.screen().texts());
}
