//! 2564 HandoffToHuman: generated from compose; renders and answers its checks.

use ely_ai::{handoff_to_human};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(handoff_to_human().reason("Refunds need a person").people(vec!["Maya".into()]).statuses(vec![0]).queue(3).on_handoff(move || said.set("handoff".into())))))
}

#[test]
fn handoff_to_human_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Refunds need a person").unwrap(), "missing {}; on screen: {:?}", "text:Refunds need a person", app.screen().texts());
    app.press("text:HAND OFF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:handoff").unwrap(), "missing {}; on screen: {:?}", "text:said:handoff", app.screen().texts());
}
