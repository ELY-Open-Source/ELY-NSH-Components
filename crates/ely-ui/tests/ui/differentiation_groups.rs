//! 1002 DifferentiationGroups: generated from compose; renders and answers its checks.

use ely_education::{differentiation_groups};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(differentiation_groups().students(vec!["Omar".into(), "Lina".into()]).groups(vec![0, 2]).on_regroup(move || said.set("regroup".into()))))
}

#[test]
fn differentiation_groups_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AUTO-GROUP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:regroup").unwrap(), "missing {}; on screen: {:?}", "text:said:regroup", app.screen().texts());
}
