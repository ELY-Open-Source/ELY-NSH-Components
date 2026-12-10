//! 0549 PaymentSuccessAnimation: generated from compose; renders and answers its checks.

use ely_banking::{payment_success_animation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payment_success_animation().amount("$42.00").payee("CAFE").time("09:41").on_done(move || said.set("done".into()))))
}

#[test]
fn payment_success_animation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$42.00").unwrap(), "missing {}; on screen: {:?}", "text:$42.00", app.screen().texts());
    app.press("text:DONE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done").unwrap(), "missing {}; on screen: {:?}", "text:said:done", app.screen().texts());
}
