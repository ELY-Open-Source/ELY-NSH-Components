//! 0550 PaymentFailureRetry: generated from compose; renders and answers its checks.

use ely_banking::{payment_failure_retry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payment_failure_retry().reason("CARD DECLINED").code("05").on_change(move || said.set("change".into()))))
}

#[test]
fn payment_failure_retry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CARD DECLINED").unwrap(), "missing {}; on screen: {:?}", "text:CARD DECLINED", app.screen().texts());
    app.press("text:CHANGE METHOD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:change").unwrap(), "missing {}; on screen: {:?}", "text:said:change", app.screen().texts());
}
