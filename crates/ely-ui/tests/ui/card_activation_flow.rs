//! 0520 CardActivationFlow: generated from compose; renders and answers its checks.

use ely_banking::{card_activation_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_activation_flow()))
}

#[test]
fn card_activation_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LAST 4 DIGITS").unwrap(), "missing {}; on screen: {:?}", "text:LAST 4 DIGITS", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:SECURITY CODE").unwrap(), "missing {}; on screen: {:?}", "text:SECURITY CODE", app.screen().texts());
}
