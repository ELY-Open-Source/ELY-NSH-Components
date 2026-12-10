//! 0537 BillPayList: generated from compose; renders and answers its checks.

use ely_banking::{bill_pay_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bill_pay_list().bills(vec!["POWER".into(), "WATER".into()]).amounts(vec![80.0, 20.0]).currency("USD")))
}

#[test]
fn bill_pay_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WATER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Selected total 20.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Selected total 20.00 USD", app.screen().texts());
}
