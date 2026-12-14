//! 1239 PodTable: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{pod_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(pod_table().namespaces(vec!["default".into(), "kube-system".into()]).owners(vec![0, 1]).pods(vec!["web-7f".into(), "dns-2c".into()]).phases(vec![0, 0]).restarts(vec![0, 3]).ages(vec!["2d".into(), "9d".into()]))))
}

#[test]
fn pod_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:dns-2c").unwrap(), "still shows {}; on screen: {:?}", "text:dns-2c", app.screen().texts());
    app.press("text:KUBE-SYSTEM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:dns-2c").unwrap(), "missing {}; on screen: {:?}", "text:dns-2c", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PT_ASK".into(), "QV0S0".into()), ("PT_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("PT_DELETE".into(), "QV2S0".into()), ("PT_DONE".into(), "QV3S0".into()), ("PT_EMPTY".into(), "QV4S0".into()), ("PT_LABEL".into(), "QV5S0".into()), ("PT_NO".into(), "QV6S0".into()), ("PT_PHASES".into(), "QV7S0".into()), ("PT_PHASE_NAMES".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("PT_SORT".into(), "QV9S0 {column}".into()), ("PT_SPACE".into(), "QV10S0".into()), ("PT_YES".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(pod_table().namespaces(vec!["default".into(), "kube-system".into()]).owners(vec![0, 1]).pods(vec!["web-7f".into(), "dns-2c".into()]).phases(vec![0, 0]).restarts(vec![0, 3]).ages(vec!["2d".into(), "9d".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(pod_table().namespaces(vec!["default".into(), "kube-system".into()]).owners(vec![0, 1]).pods(vec!["web-7f".into(), "dns-2c".into()]).phases(vec![0, 0]).restarts(vec![0, 3]).ages(vec!["2d".into(), "9d".into()]))))
}

#[test]
fn pod_table_overrides_copy() {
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
