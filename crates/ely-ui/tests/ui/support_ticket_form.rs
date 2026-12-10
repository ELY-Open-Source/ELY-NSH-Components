//! 0471 SupportTicketForm: generated from compose; renders and answers its checks.

use ely_finance::{support_ticket_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(support_ticket_form()))
}

#[test]
fn support_ticket_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Subject").unwrap(), "missing {}; on screen: {:?}", "label:Subject", app.screen().texts());
}
