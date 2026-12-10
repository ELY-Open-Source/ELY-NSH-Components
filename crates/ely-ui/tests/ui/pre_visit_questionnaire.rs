//! 0846 PreVisitQuestionnaire: generated from compose; renders and answers its checks.

use ely_medical::{pre_visit_questionnaire};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pre_visit_questionnaire().questions(vec!["Do you smoke?".into(), "Any new medicines?".into()]).options(vec![vec!["Yes".into(), "No".into()], vec!["Yes".into(), "No".into()]])))
}

#[test]
fn pre_visit_questionnaire_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DO YOU SMOKE?").unwrap(), "missing {}; on screen: {:?}", "text:DO YOU SMOKE?", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:ANY NEW MEDICINES?").unwrap(), "missing {}; on screen: {:?}", "text:ANY NEW MEDICINES?", app.screen().texts());
}
