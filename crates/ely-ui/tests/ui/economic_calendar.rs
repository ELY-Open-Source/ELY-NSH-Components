//! 0433 EconomicCalendar: generated from compose; renders and answers its checks.

use ely_finance::{economic_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(economic_calendar().start("2026-05-04").releases(vec![vec!["0".into(), "08:30".into(), "09:00".into(), "CPI".into()]])))
}

#[test]
fn economic_calendar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Impact level").unwrap(), "missing {}; on screen: {:?}", "label:Impact level", app.screen().texts());
}
