//! 0831 SymptomChecker: generated from compose; renders and answers its checks.

use ely_medical::{symptom_checker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(symptom_checker().symptoms(vec!["Fever".into(), "Cough".into()])))
}

#[test]
fn symptom_checker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:UNDER A DAY").unwrap(), "missing {}; on screen: {:?}", "text:UNDER A DAY", app.screen().texts());
}
