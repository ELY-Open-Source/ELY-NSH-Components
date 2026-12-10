//! 0937 ContinueLearning: generated from compose; renders and answers its checks.

use ely_education::{continue_learning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(continue_learning().course("Data Basics").lesson("Pivot tables").watched(60.0).on_resume(move || said.set("resume".into()))))
}

#[test]
fn continue_learning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Pivot tables").unwrap(), "missing {}; on screen: {:?}", "text:Pivot tables", app.screen().texts());
    app.press("text:RESUME LESSON").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resume").unwrap(), "missing {}; on screen: {:?}", "text:said:resume", app.screen().texts());
}
