//! 0525 MinimumPaymentCard: generated from compose; renders and answers its checks.

use ely_banking::{minimum_payment_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(minimum_payment_card().minimum(35.0).statement(812.4).currency("USD").on_pay(move |v: &f64| said.set(format!("pay {v:.2}").into())))))
}

#[test]
fn minimum_payment_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay 35.00").unwrap(), "missing {}; on screen: {:?}", "text:said:pay 35.00", app.screen().texts());
}
