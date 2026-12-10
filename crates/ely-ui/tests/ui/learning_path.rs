//! 0949 LearningPath: generated from compose; renders and answers its checks.

use ely_education::{learning_path};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(learning_path().goal("Data analyst").courses(vec!["Data Basics".into(), "SQL".into()]).lengths(vec!["4 weeks".into(), "6 weeks".into()]).states(vec!["Done".into(), "In progress".into()]).current(1)))
}

#[test]
fn learning_path_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Data analyst").unwrap(), "missing {}; on screen: {:?}", "text:Data analyst", app.screen().texts());
}
