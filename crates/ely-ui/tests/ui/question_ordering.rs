//! 0975 QuestionOrdering: generated from compose; renders and answers its checks.

use ely_education::{QuestionOrderingEvent, question_ordering};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_ordering().question("Order the water cycle").steps(vec!["Evaporation".into(), "Condensation".into()]).on_answer(move |e: &QuestionOrderingEvent| { if let QuestionOrderingEvent::Answer(o, _) = e { said.set(format!("order {o:?}").into()) } })))
}

#[test]
fn question_ordering_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHECK ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order [1, 0]").unwrap(), "missing {}; on screen: {:?}", "text:said:order [1, 0]", app.screen().texts());
}
