//! 0861 DiagnosisCodePicker: generated from compose; renders and answers its checks.

use ely_medical::{diagnosis_code_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(diagnosis_code_picker().codes(vec![vec!["I10".into(), "Essential hypertension".into()], vec!["E11.9".into(), "Type 2 diabetes".into()]]).on_change(move |v: &Vec<String>| { said.set(format!("codes {}", v.join(",")).into()) })))
}

#[test]
fn diagnosis_code_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Type 2 diabetes").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:codes E11.9").unwrap(), "missing {}; on screen: {:?}", "text:said:codes E11.9", app.screen().texts());
}
