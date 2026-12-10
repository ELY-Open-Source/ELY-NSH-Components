//! 1003 BehaviorTracker: generated from compose; renders and answers its checks.

use ely_education::{BehaviorTrackerEvent, behavior_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(behavior_tracker().students(vec!["Omar".into(), "Lina".into()]).on_log(move |e: &BehaviorTrackerEvent| { if let BehaviorTrackerEvent::Log(s, b) = e { said.set(format!("log {s} {b}").into()) } })))
}

#[test]
fn behavior_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STRONG FOCUS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:log 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:log 0 1", app.screen().texts());
}
