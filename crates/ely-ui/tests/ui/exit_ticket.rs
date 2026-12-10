//! 0968 ExitTicket: generated from compose; renders and answers its checks.

use ely_education::{exit_ticket};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exit_ticket().lesson("Fractions 4")))
}

#[test]
fn exit_ticket_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT TICKET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Choose a rating before submitting.").unwrap(), "missing {}; on screen: {:?}", "text:Choose a rating before submitting.", app.screen().texts());
}
