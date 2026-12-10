//! 1094 DomainVerification: generated from compose; renders and answers its checks.

use ely_saas::{domain_verification};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(domain_verification().domain("nord.io").record("ely-verify=8f2c").state(3).on_check(move || said.set("check".into()))))
}

#[test]
fn domain_verification_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ely-verify=8f2c").unwrap(), "missing {}; on screen: {:?}", "text:ely-verify=8f2c", app.screen().texts());
    app.press("text:VERIFY DOMAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:check").unwrap(), "missing {}; on screen: {:?}", "text:said:check", app.screen().texts());
}
