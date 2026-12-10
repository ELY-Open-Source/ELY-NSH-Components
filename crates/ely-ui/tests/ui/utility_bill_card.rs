//! 0538 UtilityBillCard: generated from compose; renders and answers its checks.

use ely_banking::{utility_bill_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(utility_bill_card().provider("CITY POWER").due("$84.10").on_pay(move || said.set("pay".into()))))
}

#[test]
fn utility_bill_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CITY POWER").unwrap(), "missing {}; on screen: {:?}", "text:CITY POWER", app.screen().texts());
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}
