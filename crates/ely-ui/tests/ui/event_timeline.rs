//! 1542 EventTimeline: generated from compose; renders and answers its checks.

use ely_home::{event_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_timeline().day("Today").events(vec!["Door opened".into()]).times(vec!["08:12".into()]))))
}

#[test]
fn event_timeline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/door opened/i").unwrap(), "missing {}; on screen: {:?}", "text:/door opened/i", app.screen().texts());
}
