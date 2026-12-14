//! 0926 RemoteMonitoringPanel: generated from compose; renders and answers its checks.

use ely_nsh_medical::{remote_monitoring_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(remote_monitoring_panel().patients(vec!["Ola Berg".into(), "Kari Lie".into()]).statuses(vec![0, 2]).latest(vec![vec!["68".into()], vec!["118".into()]])))
}

#[test]
fn remote_monitoring_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:68").unwrap(), "missing {}; on screen: {:?}", "text:68", app.screen().texts());
    app.press("text:NEEDS ATTENTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:68").unwrap(), "still shows {}; on screen: {:?}", "text:68", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RM_AVATAR_WORDS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 {n} | QV0S5 {n}".into()), ("RM_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5".into()), ("RM_COUNTS".into(), "QV2S0".into()), ("RM_EMPTY".into(), "QV3S0".into()), ("RM_FILTERS".into(), "QV4S0 | QV4S1".into()), ("RM_PATIENTS".into(), "QV5S0".into()), ("RM_SHOW".into(), "QV6S0".into()), ("RM_STATUSES".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("RM_TABLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(remote_monitoring_panel().patients(vec!["Ola Berg".into(), "Kari Lie".into()]).statuses(vec![0, 2]).latest(vec![vec!["68".into()], vec!["118".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(remote_monitoring_panel().patients(vec!["Ola Berg".into(), "Kari Lie".into()]).statuses(vec![0, 2]).latest(vec![vec!["68".into()], vec!["118".into()]])))
}

#[test]
fn remote_monitoring_panel_overrides_copy() {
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
