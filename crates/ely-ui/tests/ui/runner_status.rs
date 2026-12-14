//! 1193 RunnerStatus: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{runner_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(runner_status().names(vec!["linux-1".into(), "mac-1".into()]).states(vec![0, 2]).labels(vec!["x64".into(), "arm64".into()]).load(vec![vec![20.0, 30.0], vec![0.0, 0.0]]))))
}

#[test]
fn runner_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OFFLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:linux-1").unwrap(), "still shows {}; on screen: {:?}", "text:linux-1", app.screen().texts());
    assert!(app.screen().matches("text:mac-1").unwrap(), "missing {}; on screen: {:?}", "text:mac-1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RS_FILTER".into(), "QV0S0".into()), ("RS_FILTERS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("RS_LOAD".into(), "QV2S0".into()), ("RS_STATES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("RS_TALLY".into(), "QV4S0".into()), ("RS_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(runner_status().names(vec!["linux-1".into(), "mac-1".into()]).states(vec![0, 2]).labels(vec!["x64".into(), "arm64".into()]).load(vec![vec![20.0, 30.0], vec![0.0, 0.0]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(runner_status().names(vec!["linux-1".into(), "mac-1".into()]).states(vec![0, 2]).labels(vec!["x64".into(), "arm64".into()]).load(vec![vec![20.0, 30.0], vec![0.0, 0.0]]))))
}

#[test]
fn runner_status_overrides_copy() {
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
