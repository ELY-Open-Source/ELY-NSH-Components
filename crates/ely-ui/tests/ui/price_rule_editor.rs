//! 0690 PriceRuleEditor: generated from compose; renders and answers its checks.

use ely_commerce::{PriceRuleEditorEvent, price_rule_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_rule_editor().fields(vec!["CATEGORY".into()]).percent(15.0).on_save(move |e: &PriceRuleEditorEvent| { let PriceRuleEditorEvent::Save(_, p, o) = e; said.set(format!("rule {p} {o}").into()) })))
}

#[test]
fn price_rule_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE RULE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rule 15 true").unwrap(), "missing {}; on screen: {:?}", "text:said:rule 15 true", app.screen().texts());
}
