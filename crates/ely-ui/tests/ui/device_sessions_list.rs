//! 0468 DeviceSessionsList: generated from compose; renders and answers its checks.

use ely_nsh_finance::{device_sessions_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(device_sessions_list().devices(vec!["MACBOOK".into()]).details(vec!["NYC · NOW".into()])))
}

#[test]
fn device_sessions_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MACBOOK").unwrap(), "missing {}; on screen: {:?}", "text:MACBOOK", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DV_DONE".into(), "QV0S0".into()), ("DV_EMPTY".into(), "QV1S0".into()), ("DV_NO".into(), "QV2S0".into()), ("DV_PROMPT".into(), "QV3S0".into()), ("DV_SIGN_OUT".into(), "QV4S0".into()), ("DV_TITLE".into(), "QV5S0".into()), ("DV_YES".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(device_sessions_list().devices(vec!["MACBOOK".into()]).details(vec!["NYC · NOW".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(device_sessions_list().devices(vec!["MACBOOK".into()]).details(vec!["NYC · NOW".into()])))
}

#[test]
fn device_sessions_list_overrides_copy() {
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
