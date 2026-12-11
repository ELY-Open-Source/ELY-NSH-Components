//! 2626 GuardrailRules: generated from compose; renders and answers its checks.

use ely_ai::{guardrail_rules};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guardrail_rules().rules(vec!["No medical advice".into()]).notes(vec!["".into()]).on_action(move |i: &u32| said.set(format!("action {i}").into())))))
}

#[test]
fn guardrail_rules_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/No medical advice/i").unwrap(), "missing {}; on screen: {:?}", "text:/No medical advice/i", app.screen().texts());
    app.press("text:WARN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:action 1").unwrap(), "missing {}; on screen: {:?}", "text:said:action 1", app.screen().texts());
}
