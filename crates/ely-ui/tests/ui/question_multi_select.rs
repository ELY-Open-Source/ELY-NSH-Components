//! 0972 QuestionMultiSelect: generated from compose; renders and answers its checks.

use ely_education::{question_multi_select};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_multi_select().question("Which are prime?").options(vec!["2".into(), "4".into(), "5".into()]).answers(vec![0, 2]).on_answer(move |v: &Vec<u32>| said.set(format!("answer {v:?}").into()))))
}

#[test]
fn question_multi_select_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CHECK ANSWERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:answer [2]").unwrap(), "missing {}; on screen: {:?}", "text:said:answer [2]", app.screen().texts());
}
