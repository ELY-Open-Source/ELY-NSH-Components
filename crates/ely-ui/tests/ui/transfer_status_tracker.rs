//! 0509 TransferStatusTracker: generated from compose; renders and answers its checks.

use ely_nsh_banking::{transfer_status_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_status_tracker().value(3).reference("TX42")))
}

#[test]
fn transfer_status_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TX42").unwrap(), "missing {}; on screen: {:?}", "text:TX42", app.screen().texts());
    assert!(app.screen().matches("label:In transit Complete").unwrap(), "missing {}; on screen: {:?}", "label:In transit Complete", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TS_ARRIVED".into(), "QV0S0".into()), ("TS_COPY".into(), "QV1S0".into()), ("TS_DONE".into(), "QV2S0".into()), ("TS_ETA".into(), "QV3S0".into()), ("TS_MOVING".into(), "QV4S0".into()), ("TS_NEXT".into(), "QV5S0".into()), ("TS_NOW".into(), "QV6S0".into()), ("TS_OFF".into(), "QV7S0".into()), ("TS_ON".into(), "QV8S0".into()), ("TS_STEP".into(), "QV9S0 {n} {total} {name} {state}".into()), ("TS_STOPS".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into()), ("TS_TITLE".into(), "QV11S0".into()), ("TS_UNITS".into(), "QV12S0 | QV12S1 | QV12S2 | QV12S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_status_tracker().value(3).reference("TX42")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_status_tracker().value(3).reference("TX42")))
}

#[test]
fn transfer_status_tracker_overrides_copy() {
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
