//! 0529 TravelNoticeForm: generated from compose; renders and answers its checks.

use ely_banking::{travel_notice_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(travel_notice_form()))
}

#[test]
fn travel_notice_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DESTINATIONS").unwrap(), "missing {}; on screen: {:?}", "text:DESTINATIONS", app.screen().texts());
    assert!(app.screen().matches("text:TRAVEL DATES").unwrap(), "missing {}; on screen: {:?}", "text:TRAVEL DATES", app.screen().texts());
}
