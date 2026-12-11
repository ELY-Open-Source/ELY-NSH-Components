//! 2640 ComplianceReport: generated from compose; renders and answers its checks.

use ely_ai::{compliance_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compliance_report().rows(vec![vec!["Human review".into(), "EU AI Act".into(), "Passed".into(), "Log 12".into()]]).figures(vec!["18".into(), "2".into(), "3".into()]).score(78.0).on_export(move || said.set("export".into())))))
}

#[test]
fn compliance_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EU AI Act").unwrap(), "missing {}; on screen: {:?}", "text:EU AI Act", app.screen().texts());
    app.press("text:EXPORT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export").unwrap(), "missing {}; on screen: {:?}", "text:said:export", app.screen().texts());
}
