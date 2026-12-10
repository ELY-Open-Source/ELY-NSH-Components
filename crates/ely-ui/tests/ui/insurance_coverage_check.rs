//! 0911 InsuranceCoverageCheck: generated from compose; renders and answers its checks.

use ely_medical::{insurance_coverage_check};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(insurance_coverage_check().drugs(vec!["Ozempic".into()]).tiers(vec!["3".into()]).copays(vec!["520 NOK".into()]).limits(vec!["4/28d".into()]).prior(vec![0])))
}

#[test]
fn insurance_coverage_check_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OZEMPIC").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:520 NOK").unwrap(), "missing {}; on screen: {:?}", "text:520 NOK", app.screen().texts());
    assert!(app.screen().matches("text:Prescriber approval is required before reimbursement.").unwrap(), "missing {}; on screen: {:?}", "text:Prescriber approval is required before reimbursement.", app.screen().texts());
}
