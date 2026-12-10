//! 1053 EmailVerify: generated from compose; renders and answers its checks.

use ely_saas::{email_verify};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(email_verify().email("ana@nord.io").on_resend(move || said.set("resend".into()))))
}

#[test]
fn email_verify_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Check your spam folder if the code does not arrive.").unwrap(), "missing {}; on screen: {:?}", "text:Check your spam folder if the code does not arrive.", app.screen().texts());
    app.press("text:RESEND CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resend").unwrap(), "missing {}; on screen: {:?}", "text:said:resend", app.screen().texts());
    assert!(app.screen().matches("text:A new verification code was sent.").unwrap(), "missing {}; on screen: {:?}", "text:A new verification code was sent.", app.screen().texts());
}
