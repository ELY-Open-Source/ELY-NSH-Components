//! 1788 FareCalendar: generated from compose; renders and answers its checks.

use ely_travel::{fare_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fare_calendar().date("2026-12-09").lowest("£48 on 14 Dec"))))
}

#[test]
fn fare_calendar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/£48 on 14 dec/i").unwrap(), "missing {}; on screen: {:?}", "text:/£48 on 14 dec/i", app.screen().texts());
}
