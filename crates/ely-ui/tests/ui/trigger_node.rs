//! 2610 TriggerNode: generated from compose; renders and answers its checks.

use ely_ai::{trigger_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trigger_node().kind(1).live(true).next("Mon 09:00").on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[test]
fn trigger_node_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Mon 09:00$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Mon 09:00$/i", app.screen().texts());
    app.press("text:WEBHOOK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kind 2").unwrap(), "missing {}; on screen: {:?}", "text:said:kind 2", app.screen().texts());
}
