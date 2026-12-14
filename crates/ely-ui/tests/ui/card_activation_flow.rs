//! 0520 CardActivationFlow: generated from compose; renders and answers its checks.

use ely_nsh_banking::{card_activation_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_activation_flow()))
}

#[test]
fn card_activation_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LAST 4 DIGITS").unwrap(), "missing {}; on screen: {:?}", "text:LAST 4 DIGITS", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:SECURITY CODE").unwrap(), "missing {}; on screen: {:?}", "text:SECURITY CODE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CA_BACK".into(), "QV0S0".into()), ("CA_CODE".into(), "QV1S0".into()), ("CA_EXPIRY".into(), "QV2S0".into()), ("CA_EXPIRY_HINT".into(), "QV3S0".into()), ("CA_FINISH".into(), "QV4S0".into()), ("CA_LAST4".into(), "QV5S0".into()), ("CA_NEXT".into(), "QV6S0".into()), ("CA_PIN".into(), "QV7S0".into()), ("CA_STEP".into(), "QV8S0 {n} {total} {name}".into()), ("CA_STEPS".into(), "QV9S0 | QV9S1 | QV9S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_activation_flow()))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_activation_flow()))
}

#[test]
fn card_activation_flow_overrides_copy() {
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
