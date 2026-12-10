//! 1017 ClassroomBooking: generated from compose; renders and answers its checks.

use ely_education::{classroom_booking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(classroom_booking().rooms(vec!["Lab 2".into()]).taken(vec![0])))
}

#[test]
fn classroom_booking_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Booked").unwrap(), "missing {}; on screen: {:?}", "text:Booked", app.screen().texts());
}
