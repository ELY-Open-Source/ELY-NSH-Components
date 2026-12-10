//! 1057 OnboardingChecklist: generated from compose; renders and answers its checks.

use ely_saas::{onboarding_checklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(onboarding_checklist().tasks(vec!["Invite team".into(), "Connect Slack".into()]).done(vec![0]).on_change(move |v: &Vec<u32>| said.set(format!("done {v:?}").into())))))
}

#[test]
fn onboarding_checklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Connect Slack").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done [0, 1]").unwrap(), "missing {}; on screen: {:?}", "text:said:done [0, 1]", app.screen().texts());
}
