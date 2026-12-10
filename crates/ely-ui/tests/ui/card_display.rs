//! 0513 CardDisplay: generated from compose; renders and answers its checks.

use ely_banking::{card_display};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_display().bank("NORD").network("VISA").last4("4821").holder("A LEE").expiry("09/29")))
}

#[test]
fn card_display_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VISA").unwrap(), "missing {}; on screen: {:?}", "text:VISA", app.screen().texts());
    assert!(app.screen().matches("text:09/29").unwrap(), "missing {}; on screen: {:?}", "text:09/29", app.screen().texts());
}
