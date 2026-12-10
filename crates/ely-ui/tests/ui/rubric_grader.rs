//! 0983 RubricGrader: generated from compose; renders and answers its checks.

use ely_education::{RubricGraderEvent, rubric_grader};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rubric_grader().student("Omar Said").criteria(vec!["Thesis".into()]).levels(vec!["Weak".into(), "Strong".into()]).on_save(move |e: &RubricGraderEvent| { if let RubricGraderEvent::Save(l, _) = e { said.set(format!("save {l:?}").into()) } })))
}

#[test]
fn rubric_grader_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STRONG").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE GRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save [1]").unwrap(), "missing {}; on screen: {:?}", "text:said:save [1]", app.screen().texts());
}
