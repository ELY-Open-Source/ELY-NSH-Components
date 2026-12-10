//! 0482 UpcomingBills: generated from compose; renders and answers its checks.

use ely_banking::{upcoming_bills};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(upcoming_bills().names(vec!["POWER".into()]).dues(vec!["APR 9".into()]).amounts(vec!["$80".into()]).on_pay(move |i: &u32| said.set(format!("pay {i}").into()))))
}

#[test]
fn upcoming_bills_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:APR 9").unwrap(), "missing {}; on screen: {:?}", "text:APR 9", app.screen().texts());
    app.press("text:PAY BILL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pay 0", app.screen().texts());
}
