//! 0932 CourseCatalog: generated from compose; renders and answers its checks.

use ely_education::{course_catalog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_catalog().courses(vec!["Data Basics".into(), "Poetry Now".into()]).topics(vec!["Science".into(), "Arts".into()]).details(vec!["Beginner".into(), "Advanced".into()])))
}

#[test]
fn course_catalog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:POETRY NOW").unwrap(), "missing {}; on screen: {:?}", "text:POETRY NOW", app.screen().texts());
    app.press("text:SCIENCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:POETRY NOW").unwrap(), "still shows {}; on screen: {:?}", "text:POETRY NOW", app.screen().texts());
}
