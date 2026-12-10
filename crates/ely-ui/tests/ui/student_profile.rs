//! 0997 StudentProfile: generated from compose; renders and answers its checks.

use ely_education::{student_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_profile().name("Lina Haddad").bio("Year 7 · 7B").details(vec!["0713".into(), "M. Haddad".into()]).needs(vec!["Extra time".into()])))
}

#[test]
fn student_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:M. Haddad").unwrap(), "missing {}; on screen: {:?}", "text:M. Haddad", app.screen().texts());
    assert!(app.screen().matches("text:GUARDIAN").unwrap(), "missing {}; on screen: {:?}", "text:GUARDIAN", app.screen().texts());
}
