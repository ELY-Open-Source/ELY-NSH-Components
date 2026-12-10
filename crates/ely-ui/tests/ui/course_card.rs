//! 0931 CourseCard: generated from compose; renders and answers its checks.

use ely_education::{course_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_card().title("Data Basics").summary("Tables and charts").progress(40.0).on_resume(move || said.set("resume".into()))))
}

#[test]
fn course_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESUME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resume").unwrap(), "missing {}; on screen: {:?}", "text:said:resume", app.screen().texts());
}
