//! 0445 SuitabilityQuiz: generated from compose; renders and answers its checks.

use ely_finance::{suitability_quiz};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(suitability_quiz().questions(vec!["Horizon?".into()]).options(vec![vec!["SHORT".into(), "LONG".into()]]).on_finish(move |a: &Vec<u32>| said.set(format!("done {a:?}").into()))))
}

#[test]
fn suitability_quiz_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LONG").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done [1]").unwrap(), "missing {}; on screen: {:?}", "text:said:done [1]", app.screen().texts());
}
