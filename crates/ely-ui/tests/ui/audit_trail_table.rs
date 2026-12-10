//! 0447 AuditTrailTable: generated from compose; renders and answers its checks.

use ely_finance::{audit_trail_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(audit_trail_table().actors(vec!["J. DOE".into()]).actions(vec!["Changed limit".into()]).kinds(vec!["".into()]).times(vec!["09:00".into()])))
}

#[test]
fn audit_trail_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Changed limit").unwrap(), "missing {}; on screen: {:?}", "text:Changed limit", app.screen().texts());
}
