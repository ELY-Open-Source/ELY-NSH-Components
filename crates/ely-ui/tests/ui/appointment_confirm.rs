//! 0840 AppointmentConfirm: generated from compose; renders and answers its checks.

use ely_medical::{AppointmentConfirmEvent, appointment_confirm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(appointment_confirm().details(vec!["Dr. Eva Lund".into()]).on_confirm(move |e: &AppointmentConfirmEvent| { if let AppointmentConfirmEvent::Confirm(_, r) = e { said.set(format!("confirm {r}").into()) } })))
}

#[test]
fn appointment_confirm_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Dr. Eva Lund").unwrap(), "missing {}; on screen: {:?}", "text:Dr. Eva Lund", app.screen().texts());
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:confirm true").unwrap(), "missing {}; on screen: {:?}", "text:said:confirm true", app.screen().texts());
}
