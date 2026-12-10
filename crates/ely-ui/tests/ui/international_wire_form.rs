//! 0501 InternationalWireForm: generated from compose; renders and answers its checks.

use ely_banking::{international_wire_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(international_wire_form().currencies(vec!["EUR".into()]).rates(vec![0.9])))
}

#[test]
fn international_wire_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SWIFT / BIC CODE").unwrap(), "missing {}; on screen: {:?}", "text:SWIFT / BIC CODE", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:DESTINATION CURRENCY").unwrap(), "missing {}; on screen: {:?}", "text:DESTINATION CURRENCY", app.screen().texts());
}
