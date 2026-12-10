//! 0915 BloodPressureLog: generated from compose; renders and answers its checks.

use ely_medical::{BloodPressureLogEvent, blood_pressure_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(blood_pressure_log().times(vec!["08:00".into()]).systolic(vec![118.0]).diastolic(vec![76.0]).on_add(move |e: &BloodPressureLogEvent| { let BloodPressureLogEvent::Add(s, d) = e; said.set(format!("add {s} {d}").into()) })))
}

#[test]
fn blood_pressure_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:118/76").unwrap(), "missing {}; on screen: {:?}", "text:118/76", app.screen().texts());
    app.press("text:ADD READING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 120 80").unwrap(), "missing {}; on screen: {:?}", "text:said:add 120 80", app.screen().texts());
    assert!(app.screen().matches("text:120/80").unwrap(), "missing {}; on screen: {:?}", "text:120/80", app.screen().texts());
}
