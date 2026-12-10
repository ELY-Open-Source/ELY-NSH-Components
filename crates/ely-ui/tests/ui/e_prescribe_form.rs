//! 0899 EPrescribeForm: generated from compose; renders and answers its checks.

use ely_medical::{e_prescribe_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(e_prescribe_form().drugs(vec!["Amoxicillin 500 mg".into()])))
}

#[test]
fn e_prescribe_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TWICE DAILY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:/Directions/").unwrap(), "missing {}; on screen: {:?}", "label:/Directions/", app.screen().texts());
}
