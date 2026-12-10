//! 0977 QuestionMath: generated from compose; renders and answers its checks.

use ely_education::{question_math};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_math().problem("Area of a 3 by 4 rectangle").answer(12.0).unit("cm²")))
}

#[test]
fn question_math_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AREA OF A 3 BY 4 RECTANGLE").unwrap(), "missing {}; on screen: {:?}", "text:AREA OF A 3 BY 4 RECTANGLE", app.screen().texts());
}
