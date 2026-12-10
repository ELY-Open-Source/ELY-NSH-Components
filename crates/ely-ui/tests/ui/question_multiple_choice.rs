//! 0971 QuestionMultipleChoice: generated from compose; renders and answers its checks.

use ely_education::{QuestionMultipleChoiceEvent, question_multiple_choice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_multiple_choice().question("2 + 2?").options(vec!["3".into(), "4".into()]).answer(1).reason("Two pairs make four.").on_answer(move |e: &QuestionMultipleChoiceEvent| { if let QuestionMultipleChoiceEvent::Answer(i, r) = e { said.set(format!("answer {i} {r}").into()) } })))
}

#[test]
fn question_multiple_choice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CHECK ANSWER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:answer 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:answer 1 true", app.screen().texts());
    assert!(app.screen().matches("text:Two pairs make four.").unwrap(), "missing {}; on screen: {:?}", "text:Two pairs make four.", app.screen().texts());
}
