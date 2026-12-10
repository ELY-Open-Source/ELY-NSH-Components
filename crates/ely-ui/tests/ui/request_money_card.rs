//! 0503 RequestMoneyCard: generated from compose; renders and answers its checks.

use ely_banking::{request_money_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(request_money_card().name("ANA KOVAC")))
}

#[test]
fn request_money_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ANA KOVAC").unwrap(), "missing {}; on screen: {:?}", "text:ANA KOVAC", app.screen().texts());
    assert!(app.screen().matches("text:SEND REQUEST").unwrap(), "missing {}; on screen: {:?}", "text:SEND REQUEST", app.screen().texts());
}
