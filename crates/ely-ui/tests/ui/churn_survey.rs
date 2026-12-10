//! 2049 ChurnSurvey: generated from compose; renders and answers its checks.

use ely_media::{churn_survey};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(churn_survey().offer("Half off").on_stay(move || said.set("stay".into())))))
}

#[test]
fn churn_survey_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CANCEL PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Choose a reason before continuing.").unwrap(), "missing {}; on screen: {:?}", "text:Choose a reason before continuing.", app.screen().texts());
}
