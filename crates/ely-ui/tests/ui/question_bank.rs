//! 0992 QuestionBank: generated from compose; renders and answers its checks.

use ely_education::{question_bank};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_bank().questions(vec!["Define mean.".into(), "Plot y = 2x.".into()]).kinds(vec!["Short".into(), "Graph".into()]).levels(vec!["Easy".into(), "Medium".into()]).on_add(move |v: &Vec<u32>| said.set(format!("add {v:?}").into()))))
}

#[test]
fn question_bank_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PLOT Y = 2X.").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ADD 1 TO EXAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add [1]").unwrap(), "missing {}; on screen: {:?}", "text:said:add [1]", app.screen().texts());
}
