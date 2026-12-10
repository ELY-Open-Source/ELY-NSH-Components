//! 1008 EnrollmentForm: generated from compose; renders and answers its checks.

use ely_education::{enrollment_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(enrollment_form().programmes(vec!["Day school".into()]))))
}

#[test]
fn enrollment_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STUDENT NAME").unwrap(), "missing {}; on screen: {:?}", "text:STUDENT NAME", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:GUARDIAN NAME").unwrap(), "missing {}; on screen: {:?}", "text:GUARDIAN NAME", app.screen().texts());
}
