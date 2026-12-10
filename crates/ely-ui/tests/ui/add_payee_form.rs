//! 0511 AddPayeeForm: generated from compose; renders and answers its checks.

use ely_banking::{add_payee_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(add_payee_form()))
}

#[test]
fn add_payee_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Enter recipient name, account, and routing number.").unwrap(), "missing {}; on screen: {:?}", "text:Enter recipient name, account, and routing number.", app.screen().texts());
}
