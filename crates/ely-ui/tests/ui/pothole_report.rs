//! 2512 PotholeReport: generated from compose; renders and answers its checks.

use ely_gov::{pothole_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pothole_report())))
}

#[test]
fn pothole_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter location").unwrap(), "missing {}; on screen: {:?}", "text:Enter location", app.screen().texts());
}
