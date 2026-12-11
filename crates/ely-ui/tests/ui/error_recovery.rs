//! 2562 ErrorRecovery: generated from compose; renders and answers its checks.

use ely_ai::{error_recovery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(error_recovery().error("The site blocked the agent").code("HTTP 403").on_recover(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn error_recovery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HTTP 403").unwrap(), "missing {}; on screen: {:?}", "text:HTTP 403", app.screen().texts());
    app.press("text:ASK HUMAN OPERATOR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go 2").unwrap(), "missing {}; on screen: {:?}", "text:said:go 2", app.screen().texts());
}
