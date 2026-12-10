//! 0855 PatientBanner: generated from compose; renders and answers its checks.

use ely_medical::{patient_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(patient_banner().name("Lie, Ingrid").facts(vec!["54 F".into()]).allergies(vec!["PENICILLIN".into()]).flags(vec!["DNR".into()])))
}

#[test]
fn patient_banner_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PENICILLIN").unwrap(), "missing {}; on screen: {:?}", "text:PENICILLIN", app.screen().texts());
    assert!(app.screen().matches("text:DNR").unwrap(), "missing {}; on screen: {:?}", "text:DNR", app.screen().texts());
}
