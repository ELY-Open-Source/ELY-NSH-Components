//! 2309 DispatchInstruction: generated from compose; renders and answers its checks.

use ely_energy::{dispatch_instruction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dispatch_instruction().unit("Unit 3").target("380").on_acknowledge(move || said.set("ack".into())))))
}

#[test]
fn dispatch_instruction_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:380").unwrap(), "missing {}; on screen: {:?}", "text:380", app.screen().texts());
    app.press("text:ACKNOWLEDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ack").unwrap(), "missing {}; on screen: {:?}", "text:said:ack", app.screen().texts());
}
