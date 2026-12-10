//! 0651 ReturnRequestWizard: generated from compose; renders and answers its checks.

use ely_commerce::{return_request_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(return_request_wizard().items(vec!["LAMP".into(), "BULB".into()])))
}

#[test]
fn return_request_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LAMP").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:WRONG SIZE").unwrap(), "missing {}; on screen: {:?}", "text:WRONG SIZE", app.screen().texts());
}
