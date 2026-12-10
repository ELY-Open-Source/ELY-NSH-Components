//! 1165 BranchSelector: generated from compose; renders and answers its checks.

use ely_devtools::{branch_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(branch_selector().branches(vec!["main".into(), "dev".into()]).tags(vec!["v1.0".into()]).current("main")))
}

#[test]
fn branch_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:TAGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:FIND REF").unwrap(), "missing {}; on screen: {:?}", "text:FIND REF", app.screen().texts());
}
