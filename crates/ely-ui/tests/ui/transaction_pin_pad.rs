//! 0578 TransactionPinPad: generated from compose; renders and answers its checks.

use ely_banking::{transaction_pin_pad};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(transaction_pin_pad().length(4).on_complete(move |p: &String| said.set(format!("pin {p}").into())))))
}

#[test]
fn transaction_pin_pad_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:9").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:0").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pin 1904").unwrap(), "missing {}; on screen: {:?}", "text:said:pin 1904", app.screen().texts());
}
