//! 0968 ExitTicket: generated from compose; renders and answers its checks.

use ely_nsh_education::{exit_ticket};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exit_ticket().lesson("Fractions 4")))
}

#[test]
fn exit_ticket_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT TICKET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Choose a rating before submitting.").unwrap(), "missing {}; on screen: {:?}", "text:Choose a rating before submitting.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ET_ANCHORS".into(), "QV0S0 | QV0S1".into()), ("ET_ERROR".into(), "QV1S0".into()), ("ET_LEARNED".into(), "QV2S0".into()), ("ET_LEARNED_HINT".into(), "QV3S0".into()), ("ET_QUESTION".into(), "QV4S0".into()), ("ET_QUESTION_HINT".into(), "QV5S0".into()), ("ET_REQUIRED".into(), "QV6S0".into()), ("ET_RESET".into(), "QV7S0".into()), ("ET_SCALE".into(), "QV8S0".into()), ("ET_SUBMIT".into(), "QV9S0".into()), ("ET_THANKS".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exit_ticket().lesson("Fractions 4")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exit_ticket().lesson("Fractions 4")))
}

#[test]
fn exit_ticket_overrides_copy() {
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
