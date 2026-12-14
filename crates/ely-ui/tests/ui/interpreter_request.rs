//! 0853 InterpreterRequest: generated from compose; renders and answers its checks.

use ely_nsh_medical::{InterpreterRequestEvent, interpreter_request};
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IR_CLEAR".into(), "QV0S0".into()), ("IR_LANGUAGE".into(), "QV1S0".into()), ("IR_LANGUAGES".into(), "QV2S0".into()), ("IR_MODE".into(), "QV3S0".into()), ("IR_MODES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("IR_NONE".into(), "QV5S0".into()), ("IR_PICKED".into(), "QV6S0".into()), ("IR_PLACEHOLDER".into(), "QV7S0".into()), ("IR_REQUEST".into(), "QV8S0".into()), ("IR_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interpreter_request().languages(vec!["Arabic".into(), "Polish".into()]).on_request(move |e: &InterpreterRequestEvent| { let InterpreterRequestEvent::Request(l, m) = e; said.set(format!("request {l} {m}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interpreter_request().languages(vec!["Arabic".into(), "Polish".into()]).on_request(move |e: &InterpreterRequestEvent| { let InterpreterRequestEvent::Request(l, m) = e; said.set(format!("request {l} {m}").into()) })))
}

#[test]
fn interpreter_request_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
