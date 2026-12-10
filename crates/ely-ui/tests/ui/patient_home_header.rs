//! 0817 PatientHomeHeader: generated from compose; renders and answers its checks.

use ely_medical::{patient_home_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(patient_home_header().name("Ingrid").next("TUE 14:30 · DR. LUND").unread(2).on_action(move |i: &u32| { said.set(format!("action {i}").into()) })))
}

#[test]
fn patient_home_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TUE 14:30 · DR. LUND").unwrap(), "missing {}; on screen: {:?}", "text:TUE 14:30 · DR. LUND", app.screen().texts());
    app.press("label:Settings").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:action 1").unwrap(), "missing {}; on screen: {:?}", "text:said:action 1", app.screen().texts());
}
