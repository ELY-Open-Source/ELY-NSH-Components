//! 2419 AppointmentGov: generated from compose; renders and answers its checks.

use ely_gov::{appointment_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(appointment_gov().offices(vec!["Civic Center".into()]).slots(vec!["09:00".into(), "09:30".into()]).day("2026-12-09"))))
}

#[test]
fn appointment_gov_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^09:30$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^09:30$/i", app.screen().texts());
    assert!(app.screen().matches("text:SERVICE OFFICE").unwrap(), "missing {}; on screen: {:?}", "text:SERVICE OFFICE", app.screen().texts());
    assert!(app.screen().matches("text:BOOK APPOINTMENT").unwrap(), "missing {}; on screen: {:?}", "text:BOOK APPOINTMENT", app.screen().texts());
}
