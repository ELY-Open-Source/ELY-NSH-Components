//! 0787 LockerPickupCode: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{locker_pickup_code};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(locker_pickup_code().code("482913").locker("STORGATA · 14")))
}

#[test]
fn locker_pickup_code_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STORGATA · 14").unwrap(), "missing {}; on screen: {:?}", "text:STORGATA · 14", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LK_CODE".into(), "QV0S0".into()), ("LK_COPY".into(), "QV1S0".into()), ("LK_LAPSED".into(), "QV2S0".into()), ("LK_LEFT".into(), "QV3S0".into()), ("LK_QR".into(), "QV4S0".into()), ("LK_TITLE".into(), "QV5S0".into()), ("LK_UNITS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(locker_pickup_code().code("482913").locker("STORGATA · 14")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(locker_pickup_code().code("482913").locker("STORGATA · 14")))
}

#[test]
fn locker_pickup_code_overrides_copy() {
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
