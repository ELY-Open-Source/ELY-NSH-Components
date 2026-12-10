//! 0726 PutawayTask: generated from compose; renders and answers its checks.

use ely_logistics::{putaway_task};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(putaway_task().sku("LAMP-OAK").quantity(12).from("DOCK 2").bin("A-01-03")))
}

#[test]
fn putaway_task_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LAMP-OAK").unwrap(), "missing {}; on screen: {:?}", "text:LAMP-OAK", app.screen().texts());
    assert!(app.screen().matches("text:A-01-03").unwrap(), "missing {}; on screen: {:?}", "text:A-01-03", app.screen().texts());
}
