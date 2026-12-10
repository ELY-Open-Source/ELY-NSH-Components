//! 0901 DosageCalculator: generated from compose; renders and answers its checks.

use ely_medical::{dosage_calculator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dosage_calculator().drug("PARACETAMOL").max(1000.0)))
}

#[test]
fn dosage_calculator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Calculated dose 300 mg").unwrap(), "missing {}; on screen: {:?}", "label:Calculated dose 300 mg", app.screen().texts());
    assert!(app.screen().matches("label:Volume to draw 12.5 mL").unwrap(), "missing {}; on screen: {:?}", "label:Volume to draw 12.5 mL", app.screen().texts());
}
