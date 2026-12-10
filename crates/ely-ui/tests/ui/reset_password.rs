//! 1050 ResetPassword: generated from compose; renders and answers its checks.

use ely_saas::{reset_password};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reset_password().min(8)))
}

#[test]
fn reset_password_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Missing").unwrap(), "missing {}; on screen: {:?}", "text:Missing", app.screen().texts());
    assert!(app.screen().matches("text:SAVE PASSWORD").unwrap(), "missing {}; on screen: {:?}", "text:SAVE PASSWORD", app.screen().texts());
}
