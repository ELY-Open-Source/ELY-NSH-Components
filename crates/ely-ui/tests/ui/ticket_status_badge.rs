//! 1147 TicketStatusBadge: generated from compose; renders and answers its checks.

use ely_saas::{ticket_status_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ticket_status_badge().status(1).due(1.0)))
}

#[test]
fn ticket_status_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BREACHED").unwrap(), "missing {}; on screen: {:?}", "text:BREACHED", app.screen().texts());
}
