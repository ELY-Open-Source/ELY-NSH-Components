//! 0970 AssignmentSubmit: generated from compose; renders and answers its checks.

use ely_education::{assignment_submit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(assignment_submit().title("Essay: Rivers").files(vec!["rivers.docx".into()]).sizes(vec![48000.0]).on_submit(move |_: &String| said.set("submit".into()))))
}

#[test]
fn assignment_submit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:This is my own work").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT WORK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit").unwrap(), "missing {}; on screen: {:?}", "text:said:submit", app.screen().texts());
}
