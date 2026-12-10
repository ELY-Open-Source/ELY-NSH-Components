//! 0978 ExamTimer: generated from compose; renders and answers its checks.

use ely_education::{exam_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exam_timer().starts(0.0).ends(1.0)))
}

#[test]
fn exam_timer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Less than 5 minutes remaining. Review and submit your answers.").unwrap(), "missing {}; on screen: {:?}", "text:Less than 5 minutes remaining. Review and submit your answers.", app.screen().texts());
}
