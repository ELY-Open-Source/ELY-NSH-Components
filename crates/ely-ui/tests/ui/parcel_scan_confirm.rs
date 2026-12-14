//! 0782 ParcelScanConfirm: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{parcel_scan_confirm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(parcel_scan_confirm().prefix("1Z").expected(vec!["1Z999".into()])))
}

#[test]
fn parcel_scan_confirm_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO MATCH").unwrap(), "missing {}; on screen: {:?}", "text:NO MATCH", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PC_CAMERA".into(), "QV0S0".into()), ("PC_CONFIRM".into(), "QV1S0".into()), ("PC_CONTROLS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6".into()), ("PC_MANUAL".into(), "QV3S0".into()), ("PC_MANUAL_HINT".into(), "QV4S0".into()), ("PC_MATCH".into(), "QV5S0".into()), ("PC_NO_MATCH".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(parcel_scan_confirm().prefix("1Z").expected(vec!["1Z999".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(parcel_scan_confirm().prefix("1Z").expected(vec!["1Z999".into()])))
}

#[test]
fn parcel_scan_confirm_overrides_copy() {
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
