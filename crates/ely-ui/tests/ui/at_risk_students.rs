//! 1034 AtRiskStudents: generated from compose; renders and answers its checks.

use ely_education::{at_risk_students};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(at_risk_students().rows(vec![vec!["Omar Said".into(), "0.82".into(), "4 missed, falling quiz marks".into()]]).levels(vec![0]).on_notify(move |i: &u32| said.set(format!("notify {i}").into()))))
}

#[test]
fn at_risk_students_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Omar Said").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:NOTIFY ADVISOR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:notify 0").unwrap(), "missing {}; on screen: {:?}", "text:said:notify 0", app.screen().texts());
}
