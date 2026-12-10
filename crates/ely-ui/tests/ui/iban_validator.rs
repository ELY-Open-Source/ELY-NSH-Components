//! 0502 IbanValidator: generated from compose; renders and answers its checks.

use ely_banking::{iban_validator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(iban_validator().value("GB82 WEST 1234 5698 7654 32")))
}

#[test]
fn iban_validator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Checksum Valid").unwrap(), "missing {}; on screen: {:?}", "label:Checksum Valid", app.screen().texts());
    assert!(app.screen().matches("text:WEST").unwrap(), "missing {}; on screen: {:?}", "text:WEST", app.screen().texts());
}
