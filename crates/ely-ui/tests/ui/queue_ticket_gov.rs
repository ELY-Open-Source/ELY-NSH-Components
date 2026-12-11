//! 2420 QueueTicketGov: generated from compose; renders and answers its checks.

use ely_gov::{queue_ticket_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(queue_ticket_gov().number("A027").ahead(4).wait("12 min").window("Window 6").called(true))))
}

#[test]
fn queue_ticket_gov_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^12 min$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^12 min$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Window 6$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Window 6$/i", app.screen().texts());
    assert!(app.screen().matches("label:/Now serving Proceed to counter/i").unwrap(), "missing {}; on screen: {:?}", "label:/Now serving Proceed to counter/i", app.screen().texts());
}
