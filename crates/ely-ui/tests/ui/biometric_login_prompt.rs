//! 0577 BiometricLoginPrompt: generated from compose; renders and answers its checks.

use ely_banking::{biometric_login_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(biometric_login_prompt().open(true).failed(2).on_passcode(move || said.set("passcode".into()))))
}

#[test]
fn biometric_login_prompt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VERIFICATION FAILED").unwrap(), "missing {}; on screen: {:?}", "text:VERIFICATION FAILED", app.screen().texts());
    app.press("text:USE PASSCODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:passcode").unwrap(), "missing {}; on screen: {:?}", "text:said:passcode", app.screen().texts());
}
