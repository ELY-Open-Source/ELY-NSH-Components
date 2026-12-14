//! 0583 TrustedDevicesList: generated from compose; renders and answers its checks.

use ely_nsh_banking::{trusted_devices_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trusted_devices_list().devices(vec!["IPHONE".into(), "PIXEL".into()]).current(0)))
}

#[test]
fn trusted_devices_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PIXEL").unwrap(), "missing {}; on screen: {:?}", "text:PIXEL", app.screen().texts());
    assert!(app.screen().matches("text:REMOVE").unwrap(), "missing {}; on screen: {:?}", "text:REMOVE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DV_EMPTY".into(), "QV0S0".into()), ("DV_LABEL".into(), "QV1S0".into()), ("DV_NO".into(), "QV2S0".into()), ("DV_PROMPT".into(), "QV3S0".into()), ("DV_REMOVE".into(), "QV4S0".into()), ("DV_REMOVED".into(), "QV5S0".into()), ("DV_THIS".into(), "QV6S0 {device}".into()), ("DV_YES".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trusted_devices_list().devices(vec!["IPHONE".into(), "PIXEL".into()]).current(0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trusted_devices_list().devices(vec!["IPHONE".into(), "PIXEL".into()]).current(0)))
}

#[test]
fn trusted_devices_list_overrides_copy() {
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
