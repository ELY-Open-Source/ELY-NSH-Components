//! 2357 DayAheadBids: generated from compose; renders and answers its checks.

use ely_energy::{day_ahead_bids};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(day_ahead_bids().hours(vec!["H08".into()]).bids(vec![vec!["40".into(), "62.5".into()]]).on_submit(move || said.set("submit".into())))))
}

#[test]
fn day_ahead_bids_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:62.5").unwrap(), "missing {}; on screen: {:?}", "text:62.5", app.screen().texts());
    app.press("text:SUBMIT BIDS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit").unwrap(), "missing {}; on screen: {:?}", "text:said:submit", app.screen().texts());
}
