//! 0779 CourierTaskList: generated from compose; renders and answers its checks.

use ely_logistics::{courier_task_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(courier_task_list().titles(vec!["A. BERG · 2".into()]).details(vec!["STORGATA 4 · 09-11".into()])))
}

#[test]
fn courier_task_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STORGATA 4 · 09-11").unwrap(), "missing {}; on screen: {:?}", "text:STORGATA 4 · 09-11", app.screen().texts());
}
