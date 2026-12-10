//! 0933 CourseSyllabus: generated from compose; renders and answers its checks.

use ely_education::{course_syllabus};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_syllabus().title("Data Basics").rows(vec![vec!["Week 1".into(), "".into(), "".into()], vec!["Tables".into(), "Video".into(), "Mon".into()]]).depths(vec![0, 1])))
}

#[test]
fn course_syllabus_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WEEK 1").unwrap(), "missing {}; on screen: {:?}", "text:WEEK 1", app.screen().texts());
    assert!(app.screen().matches("text:TABLES").unwrap(), "missing {}; on screen: {:?}", "text:TABLES", app.screen().texts());
}
