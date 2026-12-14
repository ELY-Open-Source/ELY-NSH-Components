//! 1241 ContainerLogs: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{container_logs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(container_logs().containers(vec!["app".into(), "proxy".into()]).owners(vec![0, 1]).lines(vec!["INFO: app ready".into(), "WARN: proxy slow".into()]))))
}

#[test]
fn container_logs_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/app ready/").unwrap(), "missing {}; on screen: {:?}", "text:/app ready/", app.screen().texts());
    assert!(!app.screen().matches("text:/proxy slow/").unwrap(), "still shows {}; on screen: {:?}", "text:/proxy slow/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CT_CONTAINER".into(), "QV0S0".into()), ("CT_COPY".into(), "QV1S0".into()), ("CT_FILTER_HINT".into(), "QV2S0".into()), ("CT_FOLLOW".into(), "QV3S0".into()), ("CT_LABEL".into(), "QV4S0".into()), ("CT_LEVELS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("CT_PAUSED".into(), "QV6S0".into()), ("CT_PICK".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(container_logs().containers(vec!["app".into(), "proxy".into()]).owners(vec![0, 1]).lines(vec!["INFO: app ready".into(), "WARN: proxy slow".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(container_logs().containers(vec!["app".into(), "proxy".into()]).owners(vec![0, 1]).lines(vec!["INFO: app ready".into(), "WARN: proxy slow".into()]))))
}

#[test]
fn container_logs_overrides_copy() {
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
