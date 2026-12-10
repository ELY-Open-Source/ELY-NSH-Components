//! 0541 RefundRequestForm: generated from compose; renders and answers its checks.

use ely_banking::{refund_request_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_request_form().items(vec!["LAMP".into()])))
}

#[test]
fn refund_request_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LAMP").unwrap(), "missing {}; on screen: {:?}", "text:LAMP", app.screen().texts());
    assert!(app.screen().matches("text:REFUND REASON").unwrap(), "missing {}; on screen: {:?}", "text:REFUND REASON", app.screen().texts());
}
