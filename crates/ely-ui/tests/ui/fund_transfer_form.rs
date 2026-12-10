//! 0457 FundTransferForm: generated from compose; renders and answers its checks.

use ely_finance::{fund_transfer_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fund_transfer_form().banks(vec!["CHASE ••21".into()]).available(500.0)))
}

#[test]
fn fund_transfer_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:500.00").unwrap(), "missing {}; on screen: {:?}", "text:500.00", app.screen().texts());
    assert!(app.screen().matches("text:Select a linked bank account.").unwrap(), "missing {}; on screen: {:?}", "text:Select a linked bank account.", app.screen().texts());
}
