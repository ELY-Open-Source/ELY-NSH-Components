//! 0947 Glossary: generated from compose; renders and answers its checks.

use ely_education::{glossary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(glossary().terms(vec!["Median".into(), "Axis".into()]).meanings(vec!["The middle value".into(), "A reference line".into()])))
}

#[test]
fn glossary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Median").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:The middle value").unwrap(), "missing {}; on screen: {:?}", "text:The middle value", app.screen().texts());
}
