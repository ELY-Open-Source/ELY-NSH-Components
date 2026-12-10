//! 0853 InterpreterRequest: generated from compose; renders and answers its checks.

use ely_medical::{InterpreterRequestEvent, interpreter_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interpreter_request().languages(vec!["Arabic".into(), "Polish".into()]).on_request(move |e: &InterpreterRequestEvent| { let InterpreterRequestEvent::Request(l, m) = e; said.set(format!("request {l} {m}").into()) })))
}

#[test]
fn interpreter_request_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:POLISH").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REQUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:request Polish 0").unwrap(), "missing {}; on screen: {:?}", "text:said:request Polish 0", app.screen().texts());
}
