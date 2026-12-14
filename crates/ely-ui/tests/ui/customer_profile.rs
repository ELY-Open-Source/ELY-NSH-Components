//! 0695 CustomerProfile: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{customer_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_profile().name("ANA").actions(vec!["PLACED NS-1".into()]).kinds(vec!["ORDERS".into()]).times(vec!["APR 2".into()])))
}

#[test]
fn customer_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PLACED NS-1").unwrap(), "missing {}; on screen: {:?}", "text:PLACED NS-1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF_ADD_TAG".into(), "QV0S0".into()), ("CF_LOG".into(), "QV1S0".into()), ("CF_LOG_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5".into()), ("CF_REMOVE_TAG".into(), "QV3S0 {tag}".into()), ("CF_STATS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("CF_TAGS".into(), "QV5S0".into()), ("CF_TAG_HINT".into(), "QV6S0".into()), ("CF_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_profile().name("ANA").actions(vec!["PLACED NS-1".into()]).kinds(vec!["ORDERS".into()]).times(vec!["APR 2".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_profile().name("ANA").actions(vec!["PLACED NS-1".into()]).kinds(vec!["ORDERS".into()]).times(vec!["APR 2".into()])))
}

#[test]
fn customer_profile_overrides_copy() {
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
