//! 1206 AlertRuleEditor: generated from compose; renders and answers its checks.

use ely_devtools::{alert_rule_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alert_rule_editor().metrics(vec!["cpu".into()]).channels(vec!["Email".into()]).on_save(move |e: &ely_devtools::AlertRuleEditorEvent| { let ely_devtools::AlertRuleEditorEvent::Save(n, ..) = e; said.set(format!("save {n}").into()) }))))
}

#[test]
fn alert_rule_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE RULE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter a name for this alert rule.").unwrap(), "missing {}; on screen: {:?}", "text:Enter a name for this alert rule.", app.screen().texts());
}
