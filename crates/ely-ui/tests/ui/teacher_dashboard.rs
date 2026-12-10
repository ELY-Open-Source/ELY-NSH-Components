//! 0988 TeacherDashboard: generated from compose; renders and answers its checks.

use ely_education::{teacher_dashboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(teacher_dashboard().values(vec!["4".into(), "112".into(), "23".into(), "78%".into()]).students(vec!["Omar Said".into()]).reasons(vec!["3 missing".into()]).on_student(move |i: &u32| said.set(format!("student {i}").into()))))
}

#[test]
fn teacher_dashboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:112").unwrap(), "missing {}; on screen: {:?}", "text:112", app.screen().texts());
    app.press("text:OMAR SAID").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:student 0").unwrap(), "missing {}; on screen: {:?}", "text:said:student 0", app.screen().texts());
}
