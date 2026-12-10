//! 1699 ChargeSessionHistory: generated from compose; renders and answers its checks.

use ely_car::{charge_session_history};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_session_history().page(1).pages(3))))
}

#[test]
fn charge_session_history_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO CHARGING SESSIONS YET.").unwrap(), "missing {}; on screen: {:?}", "text:NO CHARGING SESSIONS YET.", app.screen().texts());
}
