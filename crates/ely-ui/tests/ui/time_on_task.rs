//! 1032 TimeOnTask: generated from compose; renders and answers its checks.

use ely_education::{time_on_task};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(time_on_task().values(vec!["6 h 40 m".into(), "57 m".into(), "48 m".into()])))
}

#[test]
fn time_on_task_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:6 H 40 M").unwrap(), "missing {}; on screen: {:?}", "text:6 H 40 M", app.screen().texts());
}
