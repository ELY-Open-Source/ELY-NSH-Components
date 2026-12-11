//! 2578 PromptVariables: generated from compose; renders and answers its checks.

use ely_ai::{prompt_variables};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(prompt_variables().template("Plan a trip to {{city}}").pairs(vec!["city=Lisbon".into()]))))
}

#[test]
fn prompt_variables_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Plan a trip to Lisbon").unwrap(), "missing {}; on screen: {:?}", "text:Plan a trip to Lisbon", app.screen().texts());
}
