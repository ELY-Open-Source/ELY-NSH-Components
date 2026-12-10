//! 0876 LabResultTable: generated from compose; renders and answers its checks.

use ely_medical::{lab_result_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lab_result_table().rows(vec![vec!["Sodium".into(), "139".into(), "mmol/L".into(), "135-145".into(), "".into()], vec!["Potassium".into(), "5.9".into(), "mmol/L".into(), "3.5-5.0".into(), "H".into()]])))
}

#[test]
fn lab_result_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Sodium").unwrap(), "missing {}; on screen: {:?}", "text:Sodium", app.screen().texts());
    app.press("label:Abnormal only").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Sodium").unwrap(), "still shows {}; on screen: {:?}", "text:Sodium", app.screen().texts());
}
