//! 1039 ParentReport: generated from compose; renders and answers its checks.

use ely_education::{parent_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(parent_report().student("Lina Haddad").term("Autumn 2026").comment("Lina leads her group well.").on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn parent_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Lina leads her group well.").unwrap(), "missing {}; on screen: {:?}", "text:Lina leads her group well.", app.screen().texts());
    app.press("text:MESSAGE TEACHER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1", app.screen().texts());
}
