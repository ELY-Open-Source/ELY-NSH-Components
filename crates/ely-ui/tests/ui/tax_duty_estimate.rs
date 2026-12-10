//! 0645 TaxDutyEstimate: generated from compose; renders and answers its checks.

use ely_commerce::{tax_duty_estimate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_duty_estimate().countries(vec!["NORWAY".into()]).rates(vec![vec![0.1, 0.25, 5.0]]).goods(100.0).currency("USD")))
}

#[test]
fn tax_duty_estimate_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated total 142.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Estimated total 142.50 USD", app.screen().texts());
}
