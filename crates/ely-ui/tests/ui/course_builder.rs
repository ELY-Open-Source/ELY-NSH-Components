//! 1005 CourseBuilder: generated from compose; renders and answers its checks.

use ely_education::{course_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_builder().modules(vec!["Basics".into(), "Charts".into()]).counts(vec!["1 item".into(), "1 item".into()]).items(vec!["Intro video".into(), "Bar charts".into()]).homes(vec![0, 1])))
}

#[test]
fn course_builder_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INTRO VIDEO").unwrap(), "missing {}; on screen: {:?}", "text:INTRO VIDEO", app.screen().texts());
    assert!(!app.screen().matches("text:BAR CHARTS").unwrap(), "still shows {}; on screen: {:?}", "text:BAR CHARTS", app.screen().texts());
}
