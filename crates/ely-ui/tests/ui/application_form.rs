//! 2415 ApplicationForm: generated from compose; renders and answers its checks.

use ely_gov::{application_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(application_form().service("Business licence"))))
}

#[test]
fn application_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FULL NAME").unwrap(), "missing {}; on screen: {:?}", "text:FULL NAME", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:APPLICATION TYPE").unwrap(), "missing {}; on screen: {:?}", "text:APPLICATION TYPE", app.screen().texts());
}
