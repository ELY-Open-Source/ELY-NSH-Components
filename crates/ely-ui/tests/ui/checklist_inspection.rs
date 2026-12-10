//! 2215 ChecklistInspection: generated from compose; renders and answers its checks.

use ely_industry::{ChecklistInspectionEvent, checklist_inspection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(checklist_inspection().asset("P-101A").items(vec!["No leaks".into(), "Guard on".into()]).hints(vec!["".into(), "".into()]).on_file(move |e: &ChecklistInspectionEvent| { let ChecklistInspectionEvent::File(p, _) = e; said.set(format!("file {}", p.len()).into()) }))))
}

#[test]
fn checklist_inspection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:No leaks").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:file 1").unwrap(), "missing {}; on screen: {:?}", "text:said:file 1", app.screen().texts());
}
