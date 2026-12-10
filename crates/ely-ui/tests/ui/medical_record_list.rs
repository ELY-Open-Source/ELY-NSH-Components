//! 0820 MedicalRecordList: generated from compose; renders and answers its checks.

use ely_medical::{medical_record_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(medical_record_list().records(vec![vec!["2026-03-02".into(), "Lab".into(), "Dr. Lund".into(), "Lipid panel".into()]])))
}

#[test]
fn medical_record_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Lipid panel").unwrap(), "missing {}; on screen: {:?}", "text:Lipid panel", app.screen().texts());
}
