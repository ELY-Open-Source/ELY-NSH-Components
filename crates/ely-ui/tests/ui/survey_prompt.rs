//! 0835 SurveyPrompt: generated from compose; renders and answers its checks.

use ely_medical::{survey_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(survey_prompt().visit("MAR 2 · DR. LUND").on_later(move || said.set("later".into()))))
}

#[test]
fn survey_prompt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SKIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:later").unwrap(), "missing {}; on screen: {:?}", "text:said:later", app.screen().texts());
}
