//! 0951 TeachingWhiteboard: generated from compose; renders and answers its checks.

use ely_education::{teaching_whiteboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(teaching_whiteboard().prompt("Factor x² − 9").editors(vec!["Ms Lund".into()]).pages(3).on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn teaching_whiteboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1", app.screen().texts());
}
