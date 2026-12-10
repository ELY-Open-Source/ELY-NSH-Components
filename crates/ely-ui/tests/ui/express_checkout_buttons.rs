//! 0639 ExpressCheckoutButtons: generated from compose; renders and answers its checks.

use ely_commerce::{express_checkout_buttons};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(express_checkout_buttons().wallets(vec!["PAYLINK".into(), "SHOPWAY".into()]).on_pay(move |i: &u32| said.set(format!("pay {i}").into()))))
}

#[test]
fn express_checkout_buttons_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHOPWAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pay 1", app.screen().texts());
}
