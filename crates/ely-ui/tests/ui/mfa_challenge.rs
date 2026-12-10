//! 1052 MfaChallenge: generated from compose; renders and answers its checks.

use ely_saas::{mfa_challenge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(mfa_challenge().methods(vec!["App".into(), "SMS".into(), "Recovery".into()]).on_resend(move || said.set("resend".into())))))
}

#[test]
fn mfa_challenge_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RECOVERY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:RECOVERY CODE").unwrap(), "missing {}; on screen: {:?}", "text:RECOVERY CODE", app.screen().texts());
    app.press("text:RESEND CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resend").unwrap(), "missing {}; on screen: {:?}", "text:said:resend", app.screen().texts());
}
