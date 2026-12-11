//! 2466 ContingencyPlan: generated from compose; renders and answers its checks.

use ely_gov::{contingency_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contingency_plan().plan("Flood plan").version("v4").actions(vec![vec!["Watch gauges".into()], vec!["Close underpasses".into()]]).owners(vec![vec!["Water office".into()], vec!["Traffic police".into()]]))))
}

#[test]
fn contingency_plan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Watch gauges$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Watch gauges$/i", app.screen().texts());
    app.press("text:LEVEL III").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Close underpasses$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Close underpasses$/i", app.screen().texts());
}
