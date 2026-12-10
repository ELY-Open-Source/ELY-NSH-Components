//! 0936 ProgressTracker: generated from compose; renders and answers its checks.

use ely_education::{progress_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(progress_tracker().modules(vec!["Tables".into(), "Charts".into()]).done(vec![4.0, 1.0]).totals(vec![4.0, 5.0])))
}

#[test]
fn progress_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Tables").unwrap(), "missing {}; on screen: {:?}", "text:Tables", app.screen().texts());
}
