//! 2389 PaymentHistoryEnergy: generated from compose; renders and answers its checks.

use ely_energy::{payment_history_energy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(payment_history_energy().balance(84.12).on_pay(move || said.set("pay".into())))))
}

#[test]
fn payment_history_energy_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}
