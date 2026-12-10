//! 0629 QuantityStepper: generated from compose; renders and answers its checks.

use ely_commerce::{quantity_stepper};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quantity_stepper().value(1).max(3)))
}

#[test]
fn quantity_stepper_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Quantity").unwrap(), "missing {}; on screen: {:?}", "label:Quantity", app.screen().texts());
}
