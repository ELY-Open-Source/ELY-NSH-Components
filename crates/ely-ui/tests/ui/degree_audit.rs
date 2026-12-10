//! 1015 DegreeAudit: generated from compose; renders and answers its checks.

use ely_education::{degree_audit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(degree_audit().programme("BSc Biology").requirements(vec!["Core".into()]).done(vec![30.0]).needed(vec![60.0]).remaining(vec!["BIO 301".into()])))
}

#[test]
fn degree_audit_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BIO 301").unwrap(), "missing {}; on screen: {:?}", "text:BIO 301", app.screen().texts());
    assert!(app.screen().matches("text:CORE").unwrap(), "missing {}; on screen: {:?}", "text:CORE", app.screen().texts());
}
