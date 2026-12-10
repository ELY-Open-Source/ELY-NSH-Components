//! 0954 QuizBuzzer: generated from compose; renders and answers its checks.

use ely_education::{quiz_buzzer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quiz_buzzer().question("Capital of Peru?").names(vec!["Lina".into()]).times(vec!["1.2 s".into()]).on_buzz(move || said.set("buzz".into()))))
}

#[test]
fn quiz_buzzer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BUZZ IN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buzz").unwrap(), "missing {}; on screen: {:?}", "text:said:buzz", app.screen().texts());
}
