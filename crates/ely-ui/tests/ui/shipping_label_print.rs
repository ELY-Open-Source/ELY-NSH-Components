//! 0693 ShippingLabelPrint: generated from compose; renders and answers its checks.

use ely_commerce::{ShippingLabelPrintEvent, shipping_label_print};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipping_label_print().services(vec!["GROUND".into(), "AIR".into()]).tracking("PN0042").on_print(move |e: &ShippingLabelPrintEvent| { let ShippingLabelPrintEvent::Print(s, w) = e; said.set(format!("label {s} {w}").into()) })))
}

#[test]
fn shipping_label_print_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AIR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PRINT LABEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:label 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:label 1 1", app.screen().texts());
}
