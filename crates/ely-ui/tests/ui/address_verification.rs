//! 0573 AddressVerification: generated from compose; renders and answers its checks.

use ely_banking::{address_verification};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(address_verification().value(vec!["12 HARBOR ST".into()]))))
}

#[test]
fn address_verification_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VERIFY ADDRESS").unwrap(), "missing {}; on screen: {:?}", "text:VERIFY ADDRESS", app.screen().texts());
    assert!(app.screen().matches("text:PROOF OF ADDRESS").unwrap(), "missing {}; on screen: {:?}", "text:PROOF OF ADDRESS", app.screen().texts());
}
