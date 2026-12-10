//! 0812 BillingRulesEditor: generated from compose; renders and answers its checks.

use ely_logistics::{billing_rules_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(billing_rules_editor().rules(vec!["PALLET IN".into()]).charges(vec!["4.50 / PALLET".into()]).fields(vec!["WEIGHT".into()])))
}

#[test]
fn billing_rules_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:4.50 / PALLET").unwrap(), "missing {}; on screen: {:?}", "text:4.50 / PALLET", app.screen().texts());
}
