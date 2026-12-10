//! 0874 LabOrderForm: generated from compose; renders and answers its checks.

use ely_medical::{LabOrderFormEvent, lab_order_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lab_order_form().tests(vec!["CBC".into(), "HbA1c".into()]).on_order(move |e: &LabOrderFormEvent| { let LabOrderFormEvent::Order(t, _, _) = e; said.set(format!("order {}", t.join(",")).into()) })))
}

#[test]
fn lab_order_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HBA1C").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order HbA1c").unwrap(), "missing {}; on screen: {:?}", "text:said:order HbA1c", app.screen().texts());
}
