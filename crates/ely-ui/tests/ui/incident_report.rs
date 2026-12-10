//! 1025 IncidentReport: generated from compose; renders and answers its checks.

use ely_education::{incident_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(incident_report())))
}

#[test]
fn incident_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FILE REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Complete all required fields before filing.").unwrap(), "missing {}; on screen: {:?}", "text:Complete all required fields before filing.", app.screen().texts());
}
