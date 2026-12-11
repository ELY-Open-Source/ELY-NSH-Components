//! 2549 PlanChecklist: generated from compose; renders and answers its checks.

use ely_ai::{plan_checklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(plan_checklist().steps(vec!["Find fares".into(), "Book seat".into()]).done(vec!["Find fares".into()]).on_approve(move || said.set("approve".into())))))
}

#[test]
fn plan_checklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Book seat/i").unwrap(), "missing {}; on screen: {:?}", "text:/Book seat/i", app.screen().texts());
    app.press("text:APPROVE PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:approve").unwrap(), "missing {}; on screen: {:?}", "text:said:approve", app.screen().texts());
}
