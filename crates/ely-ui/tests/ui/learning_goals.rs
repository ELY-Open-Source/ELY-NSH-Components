//! 1037 LearningGoals: generated from compose; renders and answers its checks.

use ely_education::{learning_goals};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(learning_goals().goals(vec!["Finish unit 3".into(), "Read 2 books".into()]).dates(vec!["20 Dec".into(), "31 Dec".into()]).met(vec!["Finish unit 3".into()])))
}

#[test]
fn learning_goals_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FINISH UNIT 3").unwrap(), "missing {}; on screen: {:?}", "text:FINISH UNIT 3", app.screen().texts());
}
