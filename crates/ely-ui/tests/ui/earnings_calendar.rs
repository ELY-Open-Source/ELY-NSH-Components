//! 0420 EarningsCalendar: generated from compose; renders and answers its checks.

use ely_finance::{earnings_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(earnings_calendar().reports(vec![vec!["2026-05-01".into(), "16:05".into(), "17:00".into(), "Apple".into(), "AMC".into()], vec!["2026-05-02".into(), "07:00".into(), "08:00".into(), "Nord".into(), "BMO".into()]]).watched(vec![1]).on_select(move |i: &u32| said.set(format!("report {i}").into()))))
}

#[test]
fn earnings_calendar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:APPLE").unwrap(), "missing {}; on screen: {:?}", "text:APPLE", app.screen().texts());
    app.press("text:WATCHLIST ONLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:APPLE").unwrap(), "still shows {}; on screen: {:?}", "text:APPLE", app.screen().texts());
    app.press("text:NORD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:report 1").unwrap(), "missing {}; on screen: {:?}", "text:said:report 1", app.screen().texts());
}
