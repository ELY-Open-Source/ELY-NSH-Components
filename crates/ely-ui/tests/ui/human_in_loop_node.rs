//! 2609 HumanInLoopNode: generated from compose; renders and answers its checks.

use ely_ai::{human_in_loop_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(human_in_loop_node().message("Approve the refund?").people(vec!["Maya".into()]).deadline(0.0).on_approve(move || said.set("approve".into())))))
}

#[test]
fn human_in_loop_node_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Approve the refund?").unwrap(), "missing {}; on screen: {:?}", "text:Approve the refund?", app.screen().texts());
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:approve").unwrap(), "missing {}; on screen: {:?}", "text:said:approve", app.screen().texts());
}
