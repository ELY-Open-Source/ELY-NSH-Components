//! 1134 WorkflowAutomation: generated from compose; renders and answers its checks.

use ely_saas::{workflow_automation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(workflow_automation().triggers(vec!["Invoice overdue".into(), "Seat added".into()]).fields(vec!["Plan".into()]).operators(vec!["is".into()]).steps(vec!["Email owner".into()]).on_save(move |e: &ely_saas::WorkflowAutomationEvent| { let ely_saas::WorkflowAutomationEvent::Save(t, _, s, _) = e; said.set(format!("save {t} {}", s.len()).into()) }))))
}

#[test]
fn workflow_automation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEAT ADDED").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE WORKFLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1 1", app.screen().texts());
}
