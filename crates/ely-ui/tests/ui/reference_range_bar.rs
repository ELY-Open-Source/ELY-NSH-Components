//! 0877 ReferenceRangeBar: generated from compose; renders and answers its checks.

use ely_medical::{reference_range_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reference_range_bar().value(5.9).low(3.5).high(5.0).min(2.0).max(7.0).unit("mmol/L")))
}

#[test]
fn reference_range_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Measured value 5.9 mmol/L").unwrap(), "missing {}; on screen: {:?}", "label:Measured value 5.9 mmol/L", app.screen().texts());
}
