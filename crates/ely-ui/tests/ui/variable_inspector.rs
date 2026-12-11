//! 2611 VariableInspector: generated from compose; renders and answers its checks.

use ely_ai::{variable_inspector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(variable_inspector().sections(vec!["Inputs".into()]).counts(vec![1]).fields(vec!["city".into()]).values(vec!["Lisbon".into()]))))
}

#[test]
fn variable_inspector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Lisbon/").unwrap(), "missing {}; on screen: {:?}", "text:/Lisbon/", app.screen().texts());
}
