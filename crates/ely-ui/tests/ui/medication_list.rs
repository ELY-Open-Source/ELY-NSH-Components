//! 0893 MedicationList: generated from compose; renders and answers its checks.

use ely_medical::{medication_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(medication_list().names(vec!["Metformin 500 mg".into(), "Amoxicillin 250 mg".into()]).doses(vec!["1 tab twice daily".into(), "".into()]).past(vec![1])))
}

#[test]
fn medication_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:METFORMIN 500 MG").unwrap(), "missing {}; on screen: {:?}", "text:METFORMIN 500 MG", app.screen().texts());
    assert!(!app.screen().matches("text:AMOXICILLIN 250 MG").unwrap(), "still shows {}; on screen: {:?}", "text:AMOXICILLIN 250 MG", app.screen().texts());
}
