//! 0922 CycleTracker: generated from compose; renders and answers its checks.

use ely_medical::{cycle_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cycle_tracker().day(3).cycle(28).period(5).symptoms(vec!["CRAMPS".into()]).on_log(move |v: &Vec<String>| said.set(format!("log {}", v.len()).into()))))
}

#[test]
fn cycle_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CRAMPS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG TODAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:log 1").unwrap(), "missing {}; on screen: {:?}", "text:said:log 1", app.screen().texts());
}
