//! 0973 QuestionFillBlank: generated from compose; renders and answers its checks.

use ely_education::{QuestionFillBlankEvent, question_fill_blank};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_fill_blank().parts(vec!["Water boils at".into(), "degrees.".into()]).answers(vec!["100".into()]).on_answer(move |e: &QuestionFillBlankEvent| { if let QuestionFillBlankEvent::Answer(_, n) = e { said.set(format!("right {n}").into()) } })))
}

#[test]
fn question_fill_blank_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHECK BLANKS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:right 0").unwrap(), "missing {}; on screen: {:?}", "text:said:right 0", app.screen().texts());
}
