//! 0994 AssignmentCreator: generated from compose; renders and answers its checks.

use ely_education::{assignment_creator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(assignment_creator().classes(vec!["7B".into()])))
}

#[test]
fn assignment_creator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ASSIGN NOW").unwrap(), "missing {}; on screen: {:?}", "text:ASSIGN NOW", app.screen().texts());
}
