//! 0699 ChannelSyncStatus: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{channel_sync_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(channel_sync_status().channels(vec!["MARKETPLACE".into()]).states(vec![2]).times(vec![0.0]).errors(vec!["TOKEN EXPIRED".into()]).on_sync(move |i: &u32| said.set(format!("sync {i}").into()))))
}

#[test]
fn channel_sync_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TOKEN EXPIRED").unwrap(), "missing {}; on screen: {:?}", "text:TOKEN EXPIRED", app.screen().texts());
    app.press("text:SYNC NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sync 0").unwrap(), "missing {}; on screen: {:?}", "text:said:sync 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CY_LAST".into(), "QV0S0".into()), ("CY_STATE".into(), "QV1S0 {name} {state}".into()), ("CY_STATES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("CY_SYNC".into(), "QV3S0".into()), ("CY_TITLE".into(), "QV4S0".into()), ("CY_UNITS".into(), "QV5S0 | QV5S1 {n} | QV5S2 {n} | QV5S3 {n} | QV5S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(channel_sync_status().channels(vec!["MARKETPLACE".into()]).states(vec![2]).times(vec![0.0]).errors(vec!["TOKEN EXPIRED".into()]).on_sync(move |i: &u32| said.set(format!("sync {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(channel_sync_status().channels(vec!["MARKETPLACE".into()]).states(vec![2]).times(vec![0.0]).errors(vec!["TOKEN EXPIRED".into()]).on_sync(move |i: &u32| said.set(format!("sync {i}").into()))))
}

#[test]
fn channel_sync_status_overrides_copy() {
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
