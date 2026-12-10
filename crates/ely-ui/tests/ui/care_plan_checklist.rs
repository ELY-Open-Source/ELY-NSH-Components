//! 0829 CarePlanChecklist: generated from compose; renders and answers its checks.

use ely_medical::{care_plan_checklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(care_plan_checklist().tasks(vec!["Walk 20 min".into(), "Log weight".into()]).on_change(move |v: &Vec<String>| { said.set(format!("done {}", v.len()).into()) })))
}

#[test]
fn care_plan_checklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WALK 20 MIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done 1").unwrap(), "missing {}; on screen: {:?}", "text:said:done 1", app.screen().texts());
}
