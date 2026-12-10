//! 0924 BreathingExercise: generated from compose; renders and answers its checks.

use ely_medical::{breathing_exercise};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(breathing_exercise().phase(1).progress(0.5).on_stop(move || said.set("stop".into()))))
}

#[test]
fn breathing_exercise_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START SESSION").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:START SESSION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop").unwrap(), "missing {}; on screen: {:?}", "text:said:stop", app.screen().texts());
}
