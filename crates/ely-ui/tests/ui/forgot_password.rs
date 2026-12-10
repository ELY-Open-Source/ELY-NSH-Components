//! 1049 ForgotPassword: generated from compose; renders and answers its checks.

use ely_saas::{forgot_password};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(forgot_password().on_back(move || said.set("back".into()))))
}

#[test]
fn forgot_password_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEND RESET LINK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:If that address is registered, a reset link is on its way.").unwrap(), "missing {}; on screen: {:?}", "text:If that address is registered, a reset link is on its way.", app.screen().texts());
    app.press("text:Back to sign in").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:back").unwrap(), "missing {}; on screen: {:?}", "text:said:back", app.screen().texts());
}
