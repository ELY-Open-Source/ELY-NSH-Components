//! 0993 ExamBuilder: generated from compose; renders and answers its checks.

use ely_education::{exam_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exam_builder().title("Unit 3 test").questions(vec!["Define mean.".into()]).points(vec![4.0]).chosen(vec!["Define mean.".into()]).on_publish(move || said.set("publish".into()))))
}

#[test]
fn exam_builder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISH EXAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:publish").unwrap(), "missing {}; on screen: {:?}", "text:said:publish", app.screen().texts());
}
