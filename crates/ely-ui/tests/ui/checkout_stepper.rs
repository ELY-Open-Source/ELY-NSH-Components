//! 0633 CheckoutStepper: generated from compose; renders and answers its checks.

use ely_commerce::{checkout_stepper};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(checkout_stepper().steps(vec!["CART".into(), "SHIP".into(), "PAY".into()]).on_change(move |i: &u32| said.set(format!("step {i}").into()))))
}

#[test]
fn checkout_stepper_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}
