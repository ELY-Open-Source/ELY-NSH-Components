//! 1955 TwoStepVerify: generated from compose; renders and answers its checks.

use ely_social::{two_step_verify};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(two_step_verify().secret("JBSWY3DPEHPK3PXP").on_method(move |i: &u32| said.set(format!("method {i}").into())))))
}

#[test]
fn two_step_verify_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TEXT MESSAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:method 1").unwrap(), "missing {}; on screen: {:?}", "text:said:method 1", app.screen().texts());
}
