//! 0844 WaitTimeIndicator: generated from compose; renders and answers its checks.

use ely_medical::{wait_time_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(wait_time_indicator().minutes(25.0).ahead(4)))
}

#[test]
fn wait_time_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Patients ahead 4").unwrap(), "missing {}; on screen: {:?}", "label:Patients ahead 4", app.screen().texts());
}
