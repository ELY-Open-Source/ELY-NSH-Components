//! 0459 WithdrawalStatus: generated from compose; renders and answers its checks.

use ely_nsh_finance::{withdrawal_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(withdrawal_status().terms(vec!["$2,000".into()])))
}

#[test]
fn withdrawal_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$2,000").unwrap(), "missing {}; on screen: {:?}", "text:$2,000", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WS_CANCEL".into(), "QV0S0".into()), ("WS_CANCELLED".into(), "QV1S0".into()), ("WS_DONE".into(), "QV2S0".into()), ("WS_NEXT".into(), "QV3S0".into()), ("WS_NO".into(), "QV4S0".into()), ("WS_NOW".into(), "QV5S0".into()), ("WS_PROMPT".into(), "QV6S0".into()), ("WS_STEP".into(), "QV7S0 {n} {total} {name} {state}".into()), ("WS_STOPS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into()), ("WS_TERMS".into(), "QV9S0".into()), ("WS_TERM_NAMES".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into()), ("WS_TITLE".into(), "QV11S0".into()), ("WS_YES".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(withdrawal_status().terms(vec!["$2,000".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(withdrawal_status().terms(vec!["$2,000".into()])))
}

#[test]
fn withdrawal_status_overrides_copy() {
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
