//! 0995 GradingQueue: generated from compose; renders and answers its checks.

use ely_education::{grading_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(grading_queue().names(vec!["Omar".into(), "Lina".into()]).works(vec!["Essay · 09:12".into(), "Essay · 08:40".into()]).states(vec![0, 1])))
}

#[test]
fn grading_queue_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OMAR").unwrap(), "missing {}; on screen: {:?}", "text:OMAR", app.screen().texts());
    assert!(!app.screen().matches("text:LINA").unwrap(), "still shows {}; on screen: {:?}", "text:LINA", app.screen().texts());
}
