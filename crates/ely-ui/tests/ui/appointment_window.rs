//! 0776 AppointmentWindow: generated from compose; renders and answers its checks.

use ely_logistics::{AppointmentWindowEvent, appointment_window};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(appointment_window().opens("06:00").closes("18:00").on_confirm(move |e: &AppointmentWindowEvent| { let AppointmentWindowEvent::Confirm(_, f, t) = e; said.set(format!("confirm {f} {t}").into()) })))
}

#[test]
fn appointment_window_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONFIRM SLOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:confirm 06:00 18:00").unwrap(), "missing {}; on screen: {:?}", "text:said:confirm 06:00 18:00", app.screen().texts());
}
