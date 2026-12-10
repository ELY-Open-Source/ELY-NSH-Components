//! 0935 LessonOutline: generated from compose; renders and answers its checks.

use ely_education::{lesson_outline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lesson_outline().lessons(vec!["Intro".into(), "Tables".into()]).lengths(vec!["Video · 6 min".into(), "Video · 9 min".into()]).current(1)))
}

#[test]
fn lesson_outline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Video · 9 min").unwrap(), "missing {}; on screen: {:?}", "text:Video · 9 min", app.screen().texts());
}
