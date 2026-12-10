//! 0806 SlaComplianceCard: generated from compose; renders and answers its checks.

use ely_logistics::{sla_compliance_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sla_compliance_card().customer("NORDHUS").compliance(97.2).slas(vec!["DOCK TO STOCK".into()]).results(vec!["24 H / 19 H".into()])))
}

#[test]
fn sla_compliance_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:24 H / 19 H").unwrap(), "missing {}; on screen: {:?}", "text:24 H / 19 H", app.screen().texts());
}
