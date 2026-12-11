//! 2607 ConditionNode: generated from compose; renders and answers its checks.

use ely_ai::{condition_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(condition_node().fields(vec!["score".into()]).result(1))))
}

#[test]
fn condition_node_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/True branch Taken/i").unwrap(), "missing {}; on screen: {:?}", "label:/True branch Taken/i", app.screen().texts());
}
