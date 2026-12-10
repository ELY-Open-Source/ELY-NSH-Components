//! 0518 PinChangeForm: generated from compose; renders and answers its checks.

use ely_banking::{pin_change_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(pin_change_form().length(4)).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn pin_change_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NEW PIN").unwrap(), "missing {}; on screen: {:?}", "text:NEW PIN", app.screen().texts());
    assert!(app.screen().matches("text:Enter all four digits.").unwrap(), "missing {}; on screen: {:?}", "text:Enter all four digits.", app.screen().texts());
}
