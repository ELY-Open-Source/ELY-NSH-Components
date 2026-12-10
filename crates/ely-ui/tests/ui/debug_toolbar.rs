//! 1262 DebugToolbar: generated from compose; renders and answers its checks.

use ely_devtools::{debug_toolbar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(debug_toolbar().halted(true).location("main.rs:12").on_use(move |i: &u32| said.set(format!("use {i}").into()))))
}

#[test]
fn debug_toolbar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Stop").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 5").unwrap(), "missing {}; on screen: {:?}", "text:said:use 5", app.screen().texts());
}
