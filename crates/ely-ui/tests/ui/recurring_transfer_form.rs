//! 0500 RecurringTransferForm: generated from compose; renders and answers its checks.

use ely_banking::{recurring_transfer_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(recurring_transfer_form().payees(vec!["ANA".into()])).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn recurring_transfer_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select payee").unwrap(), "missing {}; on screen: {:?}", "text:Select payee", app.screen().texts());
}
