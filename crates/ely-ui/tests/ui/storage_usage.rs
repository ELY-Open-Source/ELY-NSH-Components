//! 1438 StorageUsage: generated from compose; renders and answers its checks.

use ely_nsh_video::{storage_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(storage_usage().free("1.2 TB").kinds(vec!["Media".into(), "Cache".into()]).sizes(vec![3200.0, 400.0]))))
}

#[test]
fn storage_usage_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.2 TB").unwrap(), "missing {}; on screen: {:?}", "text:1.2 TB", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SU_DOWN".into(), "QV0S0 {delta}".into()), ("SU_FREE".into(), "QV1S0".into()), ("SU_MAP".into(), "QV2S0".into()), ("SU_PERIOD".into(), "QV3S0".into()), ("SU_TOTAL".into(), "QV4S0".into()), ("SU_UNIT".into(), "QV5S0".into()), ("SU_UP".into(), "QV6S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(storage_usage().free("1.2 TB").kinds(vec!["Media".into(), "Cache".into()]).sizes(vec![3200.0, 400.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(storage_usage().free("1.2 TB").kinds(vec!["Media".into(), "Cache".into()]).sizes(vec![3200.0, 400.0]))))
}

#[test]
fn storage_usage_overrides_copy() {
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
