//! 0467 TwoFactorPrompt: generated from compose; renders and answers its checks.

use ely_finance::{two_factor_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(two_factor_prompt().open(true).destination("••• 21").on_resend(move || said.set("resend".into()))))
}

#[test]
fn two_factor_prompt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESEND CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resend").unwrap(), "missing {}; on screen: {:?}", "text:said:resend", app.screen().texts());
}
