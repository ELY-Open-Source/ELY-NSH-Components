//! 0565 AutoPaySetup: generated from compose; renders and answers its checks.

use ely_banking::{auto_pay_setup};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(auto_pay_setup().accounts(vec!["CHECKING".into()])).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn auto_pay_setup_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ENABLE AUTO-PAY").unwrap(), "missing {}; on screen: {:?}", "text:ENABLE AUTO-PAY", app.screen().texts());
    assert!(app.screen().matches("text:DRAFT AMOUNT").unwrap(), "missing {}; on screen: {:?}", "text:DRAFT AMOUNT", app.screen().texts());
}
