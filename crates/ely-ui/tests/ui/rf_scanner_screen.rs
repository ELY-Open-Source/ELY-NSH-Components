//! 0739 RfScannerScreen: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{rf_scanner_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rf_scanner_screen().lines(vec!["SCAN BIN".into(), "A-01-03".into()]).signal(3).battery(0.6).on_key(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn rf_scanner_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:F2 SKIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RF_BATTERY".into(), "QV0S0".into()), ("RF_BATTERY_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 {value}".into()), ("RF_KEYS".into(), "QV2S0".into()), ("RF_KEY_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("RF_LIGHT".into(), "QV4S0".into()), ("RF_SCAN".into(), "QV5S0".into()), ("RF_SCAN_HINT".into(), "QV6S0".into()), ("RF_SCREEN".into(), "QV7S0".into()), ("RF_SIGNAL".into(), "QV8S0".into()), ("RF_SIGNAL_WORDS".into(), "QV9S0 | QV9S1 {bars} {total}".into()), ("RF_TITLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rf_scanner_screen().lines(vec!["SCAN BIN".into(), "A-01-03".into()]).signal(3).battery(0.6).on_key(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rf_scanner_screen().lines(vec!["SCAN BIN".into(), "A-01-03".into()]).signal(3).battery(0.6).on_key(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn rf_scanner_screen_overrides_copy() {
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
