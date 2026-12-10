//! 1953 ReadReceiptToggle: generated from compose; renders and answers its checks.

use ely_social::{read_receipt_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(read_receipt_toggle().checked(true).on_change(move |v: &bool| said.set(format!("receipts {v}").into())))))
}

#[test]
fn read_receipt_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Send read receipts").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:receipts false").unwrap(), "missing {}; on screen: {:?}", "text:said:receipts false", app.screen().texts());
}
