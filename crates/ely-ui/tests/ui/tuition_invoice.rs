//! 1010 TuitionInvoice: generated from compose; renders and answers its checks.

use ely_education::{tuition_invoice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tuition_invoice().balance("$4,200.00").on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn tuition_invoice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$4,200.00").unwrap(), "missing {}; on screen: {:?}", "text:$4,200.00", app.screen().texts());
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 0").unwrap(), "missing {}; on screen: {:?}", "text:said:key 0", app.screen().texts());
}
