//! 0570 OnboardingWelcome: generated from compose; renders and answers its checks.

use ely_banking::{onboarding_welcome};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(onboarding_welcome().bank("NORD").on_skip(move || said.set("skip".into()))))
}

#[test]
fn onboarding_welcome_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SKIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:skip").unwrap(), "missing {}; on screen: {:?}", "text:said:skip", app.screen().texts());
}
