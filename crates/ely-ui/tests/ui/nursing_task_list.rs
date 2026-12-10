//! 0865 NursingTaskList: generated from compose; renders and answers its checks.

use ely_medical::{nursing_task_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(nursing_task_list().tasks(vec!["08:00 4A-01 Insulin".into()]).lanes(vec![0])))
}

#[test]
fn nursing_task_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:08:00 4A-01 INSULIN").unwrap(), "missing {}; on screen: {:?}", "text:08:00 4A-01 INSULIN", app.screen().texts());
}
