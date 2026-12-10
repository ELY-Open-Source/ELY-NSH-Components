//! 0530 DisputeChargeForm: generated from compose; renders and answers its checks.

use ely_banking::{dispute_charge_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dispute_charge_form().charge(vec!["APR 2".into(), "CAFE".into(), "$4.50".into()])))
}

#[test]
fn dispute_charge_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CAFE").unwrap(), "missing {}; on screen: {:?}", "text:CAFE", app.screen().texts());
    assert!(app.screen().matches("text:Select a reason").unwrap(), "missing {}; on screen: {:?}", "text:Select a reason", app.screen().texts());
}
