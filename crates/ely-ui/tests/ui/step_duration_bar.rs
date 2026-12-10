//! 1181 StepDurationBar: generated from compose; renders and answers its checks.

use ely_devtools::{step_duration_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(step_duration_bar().steps(vec!["Build".into(), "Test".into()]).seconds(vec![40, 20])))
}

#[test]
fn step_duration_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:60s").unwrap(), "missing {}; on screen: {:?}", "text:60s", app.screen().texts());
}
