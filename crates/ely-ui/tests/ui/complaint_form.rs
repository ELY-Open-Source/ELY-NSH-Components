//! 2425 ComplaintForm: generated from compose; renders and answers its checks.

use ely_gov::{complaint_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(complaint_form().departments(vec!["Sanitation".into()]))))
}

#[test]
fn complaint_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Suggestion").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT FEEDBACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter your message").unwrap(), "missing {}; on screen: {:?}", "text:Enter your message", app.screen().texts());
}
