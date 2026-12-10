//! 0981 AnswerReview: generated from compose; renders and answers its checks.

use ely_education::{answer_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(answer_review().rows(vec![vec!["1".into(), "B".into(), "C".into(), "0".into()]]).reasons(vec!["C is the only even one.".into()])))
}

#[test]
fn answer_review_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:B").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:C is the only even one.").unwrap(), "missing {}; on screen: {:?}", "text:C is the only even one.", app.screen().texts());
}
