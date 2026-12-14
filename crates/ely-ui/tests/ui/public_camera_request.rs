//! 2507 PublicCameraRequest: generated from compose; renders and answers its checks.

use ely_nsh_gov::{public_camera_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_camera_request().cameras(vec!["Square cam 2".into()]))))
}

#[test]
fn public_camera_request_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT REQUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Select a camera").unwrap(), "missing {}; on screen: {:?}", "text:Select a camera", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PR_BAD_WINDOW".into(), "QV0S0".into()), ("PR_CAMERA".into(), "QV1S0".into()), ("PR_CASE".into(), "QV2S0".into()), ("PR_CASE_HINT".into(), "QV3S0".into()), ("PR_DAY".into(), "QV4S0".into()), ("PR_DAY_KEYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("PR_FROM".into(), "QV6S0".into()), ("PR_MONTHS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6 | QV7S7 | QV7S8 | QV7S9 | QV7S10 | QV7S11".into()), ("PR_NEED_CAMERA".into(), "QV8S0".into()), ("PR_NEED_DAY".into(), "QV9S0".into()), ("PR_NEED_REASON".into(), "QV10S0".into()), ("PR_PICK".into(), "QV11S0".into()), ("PR_REASON".into(), "QV12S0".into()), ("PR_REASON_HINT".into(), "QV13S0".into()), ("PR_SEND".into(), "QV14S0".into()), ("PR_TITLE".into(), "QV15S0".into()), ("PR_TO".into(), "QV16S0".into()), ("PR_WEEKDAYS".into(), "QV17S0 | QV17S1 | QV17S2 | QV17S3 | QV17S4 | QV17S5 | QV17S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_camera_request().cameras(vec!["Square cam 2".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_camera_request().cameras(vec!["Square cam 2".into()]))))
}

#[test]
fn public_camera_request_overrides_copy() {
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
