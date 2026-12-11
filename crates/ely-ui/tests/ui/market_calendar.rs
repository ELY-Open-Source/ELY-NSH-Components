//! 2369 MarketCalendar: generated from compose; renders and answers its checks.

use ely_energy::{market_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(market_calendar().start("2026-12-07").events(vec![vec!["1".into(), "12:00".into(), "12:30".into(), "Day-ahead auction".into(), "EPEX".into()]]))))
}

#[test]
fn market_calendar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Day-ahead auction/i").unwrap(), "missing {}; on screen: {:?}", "text:/Day-ahead auction/i", app.screen().texts());
}
