//! 2524 CitizenSurvey: generated from compose; renders and answers its checks.

use ely_gov::{citizen_survey};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(citizen_survey().questions(vec!["How clean are the streets?".into()]).options(vec![vec!["Clean".into(), "Dirty".into()]]).on_submit(move |v: &Vec<u32>| said.set(format!("sent {}", v.len()).into())))))
}

#[test]
fn citizen_survey_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^How clean are the streets.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^How clean are the streets.$/i", app.screen().texts());
    app.press("text:/^Dirty$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT SURVEY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sent 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sent 1", app.screen().texts());
}
