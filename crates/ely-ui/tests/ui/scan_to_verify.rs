//! 0731 ScanToVerify: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{scan_to_verify};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scan_to_verify().expected(vec!["4006381".into()]).scanned(vec!["9999999".into()])))
}

#[test]
fn scan_to_verify_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:UNEXPECTED BARCODE").unwrap(), "missing {}; on screen: {:?}", "text:UNEXPECTED BARCODE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SV_CAMERA".into(), "QV0S0".into()), ("SV_CONTROLS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6".into()), ("SV_COUNT".into(), "QV2S0".into()), ("SV_MATCH".into(), "QV3S0".into()), ("SV_NO".into(), "QV4S0".into()), ("SV_NONE".into(), "QV5S0".into()), ("SV_READ".into(), "QV6S0".into()), ("SV_WRONG".into(), "QV7S0".into()), ("SV_YES".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scan_to_verify().expected(vec!["4006381".into()]).scanned(vec!["9999999".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scan_to_verify().expected(vec!["4006381".into()]).scanned(vec!["9999999".into()])))
}

#[test]
fn scan_to_verify_overrides_copy() {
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
