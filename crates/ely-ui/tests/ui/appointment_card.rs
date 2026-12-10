//! 0841 AppointmentCard: generated from compose; renders and answers its checks.

use ely_medical::{appointment_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(appointment_card().doctor("DR. LUND").place("Grünerløkka Clinic").when("TUE 14:30").at(0.0).on_action(move |i: &u32| { said.set(format!("action {i}").into()) })))
}

#[test]
fn appointment_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Grünerløkka Clinic").unwrap(), "missing {}; on screen: {:?}", "text:Grünerløkka Clinic", app.screen().texts());
    app.press("text:DIRECTIONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:action 2").unwrap(), "missing {}; on screen: {:?}", "text:said:action 2", app.screen().texts());
}
