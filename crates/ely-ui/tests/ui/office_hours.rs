//! 1004 OfficeHours: generated from compose; renders and answers its checks.

use ely_education::{office_hours};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(office_hours().link("meet.example.org/lund").on_bookings(move |b: &bool| said.set(format!("open {b}").into()))))
}

#[test]
fn office_hours_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:meet.example.org/lund").unwrap(), "missing {}; on screen: {:?}", "text:meet.example.org/lund", app.screen().texts());
    app.press("label:Accept bookings").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open true").unwrap(), "missing {}; on screen: {:?}", "text:said:open true", app.screen().texts());
}
