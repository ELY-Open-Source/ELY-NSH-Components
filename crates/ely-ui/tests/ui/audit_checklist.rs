//! 2256 AuditChecklist: generated from compose; renders and answers its checks.

use ely_industry::{AuditChecklistEvent, audit_checklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audit_checklist().clauses(vec!["7.1.5 Measuring resources".into()]).on_mark(move |e: &AuditChecklistEvent| { let AuditChecklistEvent::Mark(c, f) = e; said.set(format!("mark {c} {f}").into()) }))))
}

#[test]
fn audit_checklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MINOR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mark 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:mark 0 1", app.screen().texts());
}
