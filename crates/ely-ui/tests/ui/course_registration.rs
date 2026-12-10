//! 1012 CourseRegistration: generated from compose; renders and answers its checks.

use ely_education::{course_registration};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_registration().sections(vec!["BIO 101-A".into(), "CHEM 110-B".into()]).times(vec!["Mon 9:00".into(), "Mon 9:00".into()]).credits(vec![4.0, 4.0]).slots(vec![1, 1]).cap(18.0)))
}

#[test]
fn course_registration_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BIO 101-A").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CHEM 110-B").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:SCHEDULE CONFLICT").unwrap(), "missing {}; on screen: {:?}", "text:SCHEDULE CONFLICT", app.screen().texts());
}
