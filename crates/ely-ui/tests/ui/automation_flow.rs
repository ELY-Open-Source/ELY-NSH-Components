//! 1587 AutomationFlow: generated from compose; renders and answers its checks.

use ely_home::{automation_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(automation_flow())))
}

#[test]
fn automation_flow_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AUTOMATION FLOW").unwrap(), "missing {}; on screen: {:?}", "text:AUTOMATION FLOW", app.screen().texts());
}
