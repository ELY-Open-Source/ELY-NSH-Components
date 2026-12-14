//! 0925 DeviceSyncStatus: generated from compose; renders and answers its checks.

use ely_nsh_medical::{device_sync_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(device_sync_status().devices(vec!["WATCH".into(), "SCALE".into()]).battery(vec![0.8, 0.4]).signal(vec![3, 2]).last(vec!["09:12".into(), "07:40".into()]).on_sync(move |i: &u32| said.set(format!("sync {i}").into()))))
}

#[test]
fn device_sync_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCALE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SYNC NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sync 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sync 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DY_BATTERY".into(), "QV0S0".into()), ("DY_BATTERY_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 {value}".into()), ("DY_DEVICES".into(), "QV2S0".into()), ("DY_IDLE".into(), "QV3S0".into()), ("DY_LAST".into(), "QV4S0".into()), ("DY_SIGNAL".into(), "QV5S0".into()), ("DY_SIGNAL_WORDS".into(), "QV6S0 | QV6S1 {bars} {total}".into()), ("DY_SYNC".into(), "QV7S0".into()), ("DY_SYNCING".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(device_sync_status().devices(vec!["WATCH".into(), "SCALE".into()]).battery(vec![0.8, 0.4]).signal(vec![3, 2]).last(vec!["09:12".into(), "07:40".into()]).on_sync(move |i: &u32| said.set(format!("sync {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(device_sync_status().devices(vec!["WATCH".into(), "SCALE".into()]).battery(vec![0.8, 0.4]).signal(vec![3, 2]).last(vec!["09:12".into(), "07:40".into()]).on_sync(move |i: &u32| said.set(format!("sync {i}").into()))))
}

#[test]
fn device_sync_status_overrides_copy() {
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
