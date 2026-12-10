//! 0984 AutoGradeResult: generated from compose; renders and answers its checks.

use ely_education::{auto_grade_result};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(auto_grade_result().rows(vec![vec!["mean([2,4])".into(), "3".into(), "3".into(), "Pass".into()]]).passed(1).on_rerun(move || said.set("rerun".into()))))
}

#[test]
fn auto_grade_result_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:mean([2,4])").unwrap(), "missing {}; on screen: {:?}", "text:mean([2,4])", app.screen().texts());
    app.press("text:RE-RUN TESTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rerun").unwrap(), "missing {}; on screen: {:?}", "text:said:rerun", app.screen().texts());
}
