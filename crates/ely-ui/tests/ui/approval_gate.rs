//! 1189 ApprovalGate: generated from compose; renders and answers its checks.

use ely_devtools::{approval_gate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(approval_gate().facts(vec!["Prod".into(), "v2".into(), "Ada".into()]).approvers(vec!["Lin".into()]).approvals(1).required(2).on_approve(move |n: &String| said.set(format!("yes {}", n.len()).into())))))
}

#[test]
fn approval_gate_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:yes 0").unwrap(), "missing {}; on screen: {:?}", "text:said:yes 0", app.screen().texts());
}
