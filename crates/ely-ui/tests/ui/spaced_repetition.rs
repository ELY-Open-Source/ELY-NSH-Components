//! 0942 SpacedRepetition: generated from compose; renders and answers its checks.

use ely_education::{spaced_repetition};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(spaced_repetition().counts(vec!["12".into(), "4".into(), "31".into()]).on_start(move || said.set("start".into()))))
}

#[test]
fn spaced_repetition_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:31").unwrap(), "missing {}; on screen: {:?}", "text:31", app.screen().texts());
    app.press("text:START REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}
