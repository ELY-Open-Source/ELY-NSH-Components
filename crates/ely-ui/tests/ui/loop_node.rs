//! 2608 LoopNode: generated from compose; renders and answers its checks.

use ely_ai::{loop_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loop_node().lists(vec!["leads".into()]).max(50.0).pass(3).total(12))))
}

#[test]
fn loop_node_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/3/").unwrap(), "missing {}; on screen: {:?}", "text:/3/", app.screen().texts());
    assert!(app.screen().matches("label:/Loop progress/i").unwrap(), "missing {}; on screen: {:?}", "label:/Loop progress/i", app.screen().texts());
}
