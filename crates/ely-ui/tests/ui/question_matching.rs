//! 0974 QuestionMatching: generated from compose; renders and answers its checks.

use ely_education::{question_matching};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_matching().prompts(vec!["H2O".into()]).matches(vec!["Water".into(), "Salt".into()]).answers(vec![0])))
}

#[test]
fn question_matching_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CHECK MATCHES").unwrap(), "missing {}; on screen: {:?}", "text:CHECK MATCHES", app.screen().texts());
}
