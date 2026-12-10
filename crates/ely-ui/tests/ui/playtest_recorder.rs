//! 2177 PlaytestRecorder: generated from compose; renders and answers its checks.

use ely_game::{playtest_recorder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playtest_recorder().tester("Ana").on_mark(move || said.set("mark".into())))))
}

#[test]
fn playtest_recorder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RECORD").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DROP MARKER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mark").unwrap(), "missing {}; on screen: {:?}", "text:said:mark", app.screen().texts());
}
