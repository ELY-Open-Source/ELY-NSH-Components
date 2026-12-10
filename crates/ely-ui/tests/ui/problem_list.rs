//! 0857 ProblemList: generated from compose; renders and answers its checks.

use ely_medical::{problem_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(problem_list().rows(vec![vec!["Hypertension".into(), "I10".into(), "2019".into(), "Active".into()], vec!["Ankle sprain".into(), "S93.4".into(), "2024".into(), "Resolved".into()]]).resolved(vec![1])))
}

#[test]
fn problem_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Hypertension").unwrap(), "missing {}; on screen: {:?}", "text:Hypertension", app.screen().texts());
    assert!(!app.screen().matches("text:Ankle sprain").unwrap(), "still shows {}; on screen: {:?}", "text:Ankle sprain", app.screen().texts());
    app.press("text:ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Ankle sprain").unwrap(), "missing {}; on screen: {:?}", "text:Ankle sprain", app.screen().texts());
}
