//! 0945 CodeExercise: generated from compose; renders and answers its checks.

use ely_education::{code_exercise};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(code_exercise().brief("Return the mean.").filename("mean.py").value("def mean(xs):").output(vec!["2 of 3 checks passed".into()]).on_run(move |c: &String| said.set(format!("run {c}").into()))))
}

#[test]
fn code_exercise_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2 of 3 checks passed").unwrap(), "missing {}; on screen: {:?}", "text:2 of 3 checks passed", app.screen().texts());
    app.press("text:RUN CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run def mean(xs):").unwrap(), "missing {}; on screen: {:?}", "text:said:run def mean(xs):", app.screen().texts());
}
