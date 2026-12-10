//! 0987 PracticeGenerator: generated from compose; renders and answers its checks.

use ely_education::{practice_generator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(practice_generator().topics(vec!["Fractions".into()])))
}

#[test]
fn practice_generator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GENERATE SET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Choose a topic and at least one question type.").unwrap(), "missing {}; on screen: {:?}", "text:Choose a topic and at least one question type.", app.screen().texts());
}
