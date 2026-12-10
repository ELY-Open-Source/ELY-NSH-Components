//! 1001 StandardsAlignment: generated from compose; renders and answers its checks.

use ely_education::{standards_alignment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(standards_alignment().lessons(vec!["L1".into()]).standards(vec!["7.NS.1".into(), "7.NS.2".into()]).coverage(vec![vec![2.0, 0.0]])))
}

#[test]
fn standards_alignment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:7.NS.2").unwrap(), "missing {}; on screen: {:?}", "text:7.NS.2", app.screen().texts());
}
