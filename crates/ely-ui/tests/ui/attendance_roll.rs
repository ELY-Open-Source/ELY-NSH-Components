//! 0956 AttendanceRoll: generated from compose; renders and answers its checks.

use ely_education::{attendance_roll};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(attendance_roll().date("Mon 12 Jan").names(vec!["Omar".into(), "Lina".into()]).numbers(vec!["01".into(), "02".into()]).on_submit(move |v: &Vec<String>| said.set(format!("submit {}", v.len()).into()))))
}

#[test]
fn attendance_roll_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MARK ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE ROLL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit 2").unwrap(), "missing {}; on screen: {:?}", "text:said:submit 2", app.screen().texts());
}
