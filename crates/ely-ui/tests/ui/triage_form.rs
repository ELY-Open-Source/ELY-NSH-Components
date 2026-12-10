//! 0870 TriageForm: generated from compose; renders and answers its checks.

use ely_medical::{TriageFormEvent, triage_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(triage_form().on_triage(move |e: &TriageFormEvent| { let TriageFormEvent::Triage(l, _, _) = e; said.set(format!("triage {l}").into()) })))
}

#[test]
fn triage_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEVEL 1").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT TRIAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:triage 0").unwrap(), "missing {}; on screen: {:?}", "text:said:triage 0", app.screen().texts());
}
