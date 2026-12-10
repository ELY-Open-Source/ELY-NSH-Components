//! 0979 ExamNavigator: generated from compose; renders and answers its checks.

use ely_education::{ExamNavigatorEvent, exam_navigator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exam_navigator().total(10).answered(vec![0, 1]).current(2).on_flag(move |e: &ExamNavigatorEvent| { if let ExamNavigatorEvent::Flag(i, f) = e { said.set(format!("flag {i} {f}").into()) } })))
}

#[test]
fn exam_navigator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FLAG FOR REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flag 2 true").unwrap(), "missing {}; on screen: {:?}", "text:said:flag 2 true", app.screen().texts());
}
