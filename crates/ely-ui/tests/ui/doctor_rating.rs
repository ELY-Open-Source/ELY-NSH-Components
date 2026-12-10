//! 0852 DoctorRating: generated from compose; renders and answers its checks.

use ely_medical::{doctor_rating};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(doctor_rating().doctor("Dr. Eva Lund")))
}

#[test]
fn doctor_rating_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CLEAR ADVICE").unwrap(), "missing {}; on screen: {:?}", "text:CLEAR ADVICE", app.screen().texts());
}
