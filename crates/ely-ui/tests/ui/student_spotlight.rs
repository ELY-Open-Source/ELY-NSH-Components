//! 0967 StudentSpotlight: generated from compose; renders and answers its checks.

use ely_education::{student_spotlight};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_spotlight().name("Lina Haddad").note("Best lab write-up").quote("The leaf gained mass in light.")))
}

#[test]
fn student_spotlight_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:The leaf gained mass in light.").unwrap(), "missing {}; on screen: {:?}", "text:The leaf gained mass in light.", app.screen().texts());
}
