//! 2526 CivicCalendar: generated from compose; renders and answers its checks.

use ely_gov::{civic_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(civic_calendar().day("2026-12-09").events(vec![vec!["2026-12-09".into(), "10:00".into(), "Tree planting".into(), "Hill Park".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn civic_calendar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Tree planting$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
