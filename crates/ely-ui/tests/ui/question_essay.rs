//! 0976 QuestionEssay: generated from compose; renders and answers its checks.

use ely_education::{question_essay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_essay().question("Why do leaves fall?").value("Trees save water in winter.").least(3).most(50).on_submit(move |_: &String| said.set("submit".into()))))
}

#[test]
fn question_essay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT ESSAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit").unwrap(), "missing {}; on screen: {:?}", "text:said:submit", app.screen().texts());
}
