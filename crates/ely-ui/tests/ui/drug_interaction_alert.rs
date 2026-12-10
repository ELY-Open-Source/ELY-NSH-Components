//! 0900 DrugInteractionAlert: generated from compose; renders and answers its checks.

use ely_medical::{drug_interaction_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(drug_interaction_alert().title("WARFARIN + IBUPROFEN").body("Higher bleeding risk.").severity(2).on_change(move || said.set("change".into()))))
}

#[test]
fn drug_interaction_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Higher bleeding risk.").unwrap(), "missing {}; on screen: {:?}", "text:Higher bleeding risk.", app.screen().texts());
    app.press("text:CHANGE ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:change").unwrap(), "missing {}; on screen: {:?}", "text:said:change", app.screen().texts());
}
