//! 0449 ComplianceAttestation: generated from compose; renders and answers its checks.

use ely_finance::{compliance_attestation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(compliance_attestation().policies(vec!["Code of ethics.".into()]).on_decline(move || said.set("decline".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn compliance_attestation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DECLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decline").unwrap(), "missing {}; on screen: {:?}", "text:said:decline", app.screen().texts());
}
