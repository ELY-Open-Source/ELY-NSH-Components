//! 0440 MarginCallAlert: generated from compose; renders and answers its checks.

use ely_finance::{margin_call_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(margin_call_alert().terms(vec!["$40,000".into(), "$12,000".into(), "$28,000".into()]).on_deposit(move || said.set("deposit".into()))))
}

#[test]
fn margin_call_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$28,000").unwrap(), "missing {}; on screen: {:?}", "text:$28,000", app.screen().texts());
    app.press("text:DEPOSIT FUNDS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deposit").unwrap(), "missing {}; on screen: {:?}", "text:said:deposit", app.screen().texts());
}
