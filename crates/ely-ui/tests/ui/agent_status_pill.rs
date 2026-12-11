//! 2560 AgentStatusPill: generated from compose; renders and answers its checks.

use ely_ai::{agent_status_pill};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(agent_status_pill().state(1).task("Booking seats"))))
}

#[test]
fn agent_status_pill_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RUNNING").unwrap(), "missing {}; on screen: {:?}", "text:RUNNING", app.screen().texts());
}
