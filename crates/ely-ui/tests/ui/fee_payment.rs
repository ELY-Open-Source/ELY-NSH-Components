//! 2423 FeePayment: generated from compose; renders and answers its checks.

use ely_gov::{fee_payment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fee_payment().reference("FEE-88213").items(vec![vec!["Licence fee".into(), "120.00".into()]]).total(120.0).on_pay(move |i: &u32| said.set(format!("pay {i}").into())))))
}

#[test]
fn fee_payment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Licence fee$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Licence fee$/i", app.screen().texts());
    app.press("text:QR PAY").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PAY FEE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pay 1", app.screen().texts());
}
