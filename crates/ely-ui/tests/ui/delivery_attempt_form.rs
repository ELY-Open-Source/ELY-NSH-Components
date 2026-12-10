//! 0785 DeliveryAttemptForm: generated from compose; renders and answers its checks.

use ely_logistics::{DeliveryAttemptFormEvent, delivery_attempt_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_attempt_form().on_record(move |e: &DeliveryAttemptFormEvent| { let DeliveryAttemptFormEvent::Record(r, n, _) = e; said.set(format!("record {r} {n}").into()) })))
}

#[test]
fn delivery_attempt_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RETURN TO SENDER").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG ATTEMPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:record 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:record 0 1", app.screen().texts());
}
