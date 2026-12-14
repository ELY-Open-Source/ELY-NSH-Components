//! 0529 TravelNoticeForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{travel_notice_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(travel_notice_form()))
}

#[test]
fn travel_notice_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DESTINATIONS").unwrap(), "missing {}; on screen: {:?}", "text:DESTINATIONS", app.screen().texts());
    assert!(app.screen().matches("text:TRAVEL DATES").unwrap(), "missing {}; on screen: {:?}", "text:TRAVEL DATES", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TN_ADD".into(), "QV0S0".into()), ("TN_DATES".into(), "QV1S0".into()), ("TN_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("TN_MISSING".into(), "QV3S0".into()), ("TN_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("TN_PHONE".into(), "QV5S0".into()), ("TN_PHONE_HINT".into(), "QV6S0".into()), ("TN_PLACEHOLDER".into(), "QV7S0".into()), ("TN_PLACES".into(), "QV8S0".into()), ("TN_REMOVE".into(), "QV9S0 {tag}".into()), ("TN_SEND".into(), "QV10S0".into()), ("TN_TITLE".into(), "QV11S0".into()), ("TN_WEEKDAYS".into(), "QV12S0 | QV12S1 | QV12S2 | QV12S3 | QV12S4 | QV12S5 | QV12S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(travel_notice_form()))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(travel_notice_form()))
}

#[test]
fn travel_notice_form_overrides_copy() {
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
