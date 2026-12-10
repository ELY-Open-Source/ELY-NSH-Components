//! 1063 SessionExpired: generated from compose; renders and answers its checks.

use ely_saas::{session_expired};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(session_expired().open(true).email("ana@nord.io").on_sign_out(move || said.set("out".into()))))
}

#[test]
fn session_expired_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SIGN OUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:out").unwrap(), "missing {}; on screen: {:?}", "text:said:out", app.screen().texts());
}
