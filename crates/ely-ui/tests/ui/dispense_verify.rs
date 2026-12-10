//! 0904 DispenseVerify: generated from compose; renders and answers its checks.

use ely_medical::{dispense_verify};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dispense_verify().expected("7046261234567").medicine("METFORMIN 500 MG")))
}

#[test]
fn dispense_verify_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Barcode match Not matched").unwrap(), "missing {}; on screen: {:?}", "label:Barcode match Not matched", app.screen().texts());
}
