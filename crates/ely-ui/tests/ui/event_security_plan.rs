//! 2497 EventSecurityPlan: generated from compose; renders and answers its checks.

use ely_gov::{event_security_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_security_plan().event("New Year concert").posts(vec![vec!["Gate A".into(), "12".into()]]).checks(vec!["Barriers set".into()]).on_check(move |v: &Vec<String>| said.set(format!("done {}", v.len()).into())))))
}

#[test]
fn event_security_plan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Gate A$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Gate A$/i", app.screen().texts());
    app.press("text:/^Barriers set$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done 1").unwrap(), "missing {}; on screen: {:?}", "text:said:done 1", app.screen().texts());
}
