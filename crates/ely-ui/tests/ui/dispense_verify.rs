//! 0904 DispenseVerify: generated from compose; renders and answers its checks.

use ely_nsh_medical::{dispense_verify};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dispense_verify().expected("7046261234567").medicine("METFORMIN 500 MG")))
}

#[test]
fn dispense_verify_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Barcode match Not matched").unwrap(), "missing {}; on screen: {:?}", "label:Barcode match Not matched", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VE_MATCH".into(), "QV0S0".into()), ("VE_MATCHES".into(), "QV1S0".into()), ("VE_NO_MATCH".into(), "QV2S0".into()), ("VE_RIGHTS".into(), "QV3S0".into()), ("VE_RIGHT_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into()), ("VE_SCAN".into(), "QV5S0".into()), ("VE_SCAN_HINT".into(), "QV6S0".into()), ("VE_VERIFY".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dispense_verify().expected("7046261234567").medicine("METFORMIN 500 MG")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dispense_verify().expected("7046261234567").medicine("METFORMIN 500 MG")))
}

#[test]
fn dispense_verify_overrides_copy() {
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
