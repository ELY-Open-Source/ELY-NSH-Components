//! 0822 LabResultCard: generated from compose; renders and answers its checks.

use ely_medical::{lab_result_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lab_result_card().test("LDL").value(4.2).unit("mmol/L").low(0.0).high(3.0).trend(vec![3.1, 3.6])))
}

#[test]
fn lab_result_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HIGH").unwrap(), "missing {}; on screen: {:?}", "text:HIGH", app.screen().texts());
}
