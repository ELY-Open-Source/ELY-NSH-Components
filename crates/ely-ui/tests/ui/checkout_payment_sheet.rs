//! 0532 CheckoutPaymentSheet: generated from compose; renders and answers its checks.

use ely_banking::{checkout_payment_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(checkout_payment_sheet().open(true).lines(vec!["$40.00".into()]).methods(vec!["VISA 4821".into()]).on_pay(move |i: &u32| said.set(format!("pay {i}").into()))))
}

#[test]
fn checkout_payment_sheet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$40.00").unwrap(), "missing {}; on screen: {:?}", "text:$40.00", app.screen().texts());
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pay 0", app.screen().texts());
}
