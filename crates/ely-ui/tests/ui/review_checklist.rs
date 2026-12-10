//! 1169 ReviewChecklist: generated from compose; renders and answers its checks.

use ely_devtools::{review_checklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(review_checklist().items(vec!["Tests pass".into()]).hints(vec!["CI is green".into()]).on_approve(move |n: &String| said.set(format!("ok {}", n.len()).into())))))
}

#[test]
fn review_checklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Tests pass").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ok 0").unwrap(), "missing {}; on screen: {:?}", "text:said:ok 0", app.screen().texts());
}
