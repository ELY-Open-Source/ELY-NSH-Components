//! 0842 QueueNumber: generated from compose; renders and answers its checks.

use ely_medical::{queue_number};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(queue_number().mine("A12").serving("A09").ahead(3).room("ROOM 4")))
}

#[test]
fn queue_number_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ROOM 4").unwrap(), "missing {}; on screen: {:?}", "text:ROOM 4", app.screen().texts());
}
