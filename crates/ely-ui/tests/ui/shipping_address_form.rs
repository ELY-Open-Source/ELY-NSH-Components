//! 0634 ShippingAddressForm: generated from compose; renders and answers its checks.

use ely_commerce::{shipping_address_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipping_address_form().countries(vec!["NORWAY".into()]).value(vec!["1 PIER".into(), "OSLO".into(), "".into(), "0150".into(), "NORWAY".into()]).on_submit(move |v: &Vec<String>| said.set(format!("ship {}", v.len()).into()))))
}

#[test]
fn shipping_address_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE ADDRESS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ship 7").unwrap(), "missing {}; on screen: {:?}", "text:said:ship 7", app.screen().texts());
}
