//! 1019 EventCalendar: generated from compose; renders and answers its checks.

use ely_education::{event_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(event_calendar().events(vec![vec!["2026-12-18".into(), "18:00".into(), "20:00".into(), "Winter concert".into(), "Hall".into()]]).kinds(vec!["Arts".into()])))
}

#[test]
fn event_calendar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WINTER CONCERT").unwrap(), "missing {}; on screen: {:?}", "text:WINTER CONCERT", app.screen().texts());
}
